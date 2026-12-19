//! Węzeł sieci. Wszystkie trzy węzły wykonują ten sam kod; rola wynika
//! wyłącznie z miejsca, w którym klient umieścił węzeł w obwodzie.
//!
//! Uproszczenie: jedno połączenie TCP przenosi dokładnie jeden obwód.

use std::io::{self, Read};
use std::net::{Ipv4Addr, Shutdown, SocketAddrV4, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use x25519_dalek::StaticSecret;

use crate::SERVER_HOST;
use crate::cell::{Cell, MAX_DATA, Relay, cmd, relay};
use crate::crypto::{HopKeys, Layer, ONIONSKIN_LEN, REPLY_LEN, node_handshake};
use crate::ui::{Console, Dir, Kind, Stage};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

/// Kierunek powrotny. Blokada obejmuje szyfrowanie i zapis razem, bo
/// komórki muszą trafić do sieci w kolejności zużycia strumienia klucza.
struct Back {
    layer: Layer,
    conn: TcpStream,
    circ: u32,
}

impl Back {
    /// Wysyła do klienta komórkę utworzoną w tym węźle.
    fn originate(&mut self, msg: &Relay, ui: &Console) -> io::Result<()> {
        let mut payload = msg.encode();
        self.layer.seal(&mut payload);
        let plain = Stage::plain("jawnie", msg.describe());
        self.layer.apply(&mut payload);
        ui.cell(Dir::Back, vec![plain, Stage::hex("+ moja warstwa", &payload)]);
        ui.log(Kind::Back, format!("← {} zaszyfrowane moim kluczem", relay::name(msg.cmd)));
        Cell { circ: self.circ, cmd: cmd::RELAY, payload }.write(&mut self.conn)
    }

    /// Dokłada warstwę do komórki otrzymanej od następnego węzła.
    fn pass(&mut self, mut payload: [u8; crate::cell::PAYLOAD_LEN], ui: &Console) -> io::Result<()> {
        let received = Stage::hex("odebrano", &payload);
        self.layer.apply(&mut payload);
        ui.cell(Dir::Back, vec![received, Stage::hex("+ moja warstwa", &payload)]);
        ui.log(Kind::Back, "← RELAY: dołożono warstwę, treść nieczytelna");
        Cell { circ: self.circ, cmd: cmd::RELAY, payload }.write(&mut self.conn)
    }
}

pub fn serve(listener: TcpListener, key: StaticSecret, server_port: u16, ui: Console) {
    let key = Arc::new(key);
    for conn in listener.incoming().flatten() {
        let (key, ui) = (key.clone(), ui.clone());
        thread::spawn(move || {
            let control = conn.try_clone();
            if let Err(e) = circuit(conn, &key, server_port, &ui) {
                ui.log(Kind::Error, format!("Obwód przerwany: {e}"));
            }
            if let Ok(c) = control {
                let _ = c.shutdown(Shutdown::Both);
            }
            ui.log(Kind::Info, "Obwód zamknięty, klucze sesyjne usunięte");
        });
    }
}

fn bad(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

fn circuit(mut prev: TcpStream, key: &StaticSecret, server_port: u16, ui: &Console) -> io::Result<()> {
    prev.set_nodelay(true)?;
    prev.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
    let create = Cell::read(&mut prev)?;
    if create.cmd != cmd::CREATE2 {
        return Err(bad("oczekiwano CREATE2"));
    }
    let (reply, keys) = node_handshake(key, &create.payload[..ONIONSKIN_LEN])
        .ok_or_else(|| bad("uzgodnienie klucza odrzucone (klient ma nieaktualny klucz?)"))?;
    Cell::new(create.circ, cmd::CREATED2, &reply).write(&mut prev)?;
    prev.set_read_timeout(None)?;

    let HopKeys { mut forward, backward, fingerprint } = keys;
    ui.log(Kind::Key, format!("CREATE2 → CREATED2: klucz sesyjny {fingerprint}"));
    ui.fact("Klucz sesyjny", fingerprint);
    ui.fact("Poprzednik", prev.peer_addr()?.to_string());
    ui.fact("Następnik", "jeszcze nieznany");

    let back = Arc::new(Mutex::new(Back { layer: backward, conn: prev.try_clone()?, circ: create.circ }));
    let mut next: Option<(TcpStream, u32)> = None;
    let mut stream: Option<TcpStream> = None;
    let result = forward_loop(&mut prev, &mut forward, &back, &mut next, &mut stream, server_port, ui);

    // Zamknięcie gniazd kończy też wątki kierunku powrotnego.
    if let Some((mut conn, circ)) = next {
        let _ = Cell::new(circ, cmd::DESTROY, &[]).write(&mut conn);
        let _ = conn.shutdown(Shutdown::Both);
    }
    if let Some(s) = stream {
        let _ = s.shutdown(Shutdown::Both);
    }
    result
}

fn forward_loop(
    prev: &mut TcpStream,
    layer: &mut Layer,
    back: &Arc<Mutex<Back>>,
    next: &mut Option<(TcpStream, u32)>,
    stream: &mut Option<TcpStream>,
    server_port: u16,
    ui: &Console,
) -> io::Result<()> {
    loop {
        let mut cell = match Cell::read(prev) {
            Ok(c) => c,
            Err(_) => return Ok(()), // poprzednik się rozłączył
        };
        match cell.cmd {
            cmd::RELAY => {}
            cmd::DESTROY => return Ok(()),
            _ => return Err(bad("nieoczekiwane polecenie komórki")),
        }
        let received = Stage::hex("odebrano", &cell.payload);
        layer.apply(&mut cell.payload);

        if !layer.recognize(&cell.payload) {
            let Some((conn, circ)) = next else {
                return Err(bad("błędny skrót: komórka została zmodyfikowana"));
            };
            ui.cell(Dir::Forward, vec![received, Stage::hex("− moja warstwa", &cell.payload)]);
            ui.log(Kind::Forward, "→ RELAY: zdjęto warstwę, treść nieczytelna");
            cell.circ = *circ;
            cell.write(conn)?;
            continue;
        }

        let msg = Relay::decode(&cell.payload).ok_or_else(|| bad("błędna komórka RELAY"))?;
        ui.cell(Dir::Forward, vec![received, Stage::plain("− moja warstwa", msg.describe())]);
        ui.log(Kind::Forward, format!("→ {}", msg.describe()));
        match msg.cmd {
            relay::EXTEND2 if next.is_none() && stream.is_none() => {
                let (conn, circ, reply) = extend(&msg.data)?;
                let addr = conn.peer_addr()?;
                ui.fact("Następnik", addr.to_string());
                ui.log(Kind::Key, format!("Obwód przedłużony do {addr}"));
                back.lock().unwrap().originate(&Relay::new(relay::EXTENDED2, 0, &reply), ui)?;
                let (mut from, back, ui) = (conn.try_clone()?, back.clone(), ui.clone());
                thread::spawn(move || {
                    while let Ok(c) = Cell::read(&mut from) {
                        if c.cmd != cmd::RELAY || back.lock().unwrap().pass(c.payload, &ui).is_err() {
                            break;
                        }
                    }
                    // Następny węzeł zniknął, więc cały obwód jest bezużyteczny.
                    let _ = back.lock().unwrap().conn.shutdown(Shutdown::Both);
                });
                *next = Some((conn, circ));
            }
            relay::BEGIN if next.is_none() => {
                if let Some(old) = stream.take() {
                    let _ = old.shutdown(Shutdown::Both);
                }
                let reply = match open_stream(&msg.data, server_port) {
                    Ok(conn) => {
                        let target =
                            format!("{} ({})", String::from_utf8_lossy(&msg.data), conn.peer_addr()?);
                        ui.fact("Następnik", target);
                        pump(conn.try_clone()?, msg.stream, back.clone(), ui.clone());
                        *stream = Some(conn);
                        Relay::new(relay::CONNECTED, msg.stream, &[])
                    }
                    Err(e) => {
                        ui.log(Kind::Error, format!("Połączenie z serwerem: {e}"));
                        Relay::new(relay::END, msg.stream, "serwer niedostępny".as_bytes())
                    }
                };
                back.lock().unwrap().originate(&reply, ui)?;
            }
            relay::DATA => {
                // Gdy serwer właśnie się rozłączył, klient dowie się o tym z END.
                if let Some(s) = stream
                    && io::Write::write_all(s, &msg.data).is_err()
                {
                    *stream = None;
                }
            }
            relay::END => {
                if let Some(s) = stream.take() {
                    let _ = s.shutdown(Shutdown::Both);
                }
            }
            _ => return Err(bad("niedozwolone polecenie RELAY")),
        }
    }
}

/// EXTEND2: IPv4 (4) | port (2) | dane uzgodnienia dla następnego węzła (84).
fn extend(data: &[u8]) -> io::Result<(TcpStream, u32, Vec<u8>)> {
    if data.len() != 6 + ONIONSKIN_LEN {
        return Err(bad("błędne EXTEND2"));
    }
    let ip = Ipv4Addr::new(data[0], data[1], data[2], data[3]);
    if !ip.is_loopback() {
        return Err(bad("symulacja łączy się tylko z 127.0.0.1"));
    }
    let mut conn = TcpStream::connect(SocketAddrV4::new(ip, u16::from_be_bytes([data[4], data[5]])))?;
    conn.set_nodelay(true)?;
    conn.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
    let circ = random_circ();
    Cell::new(circ, cmd::CREATE2, &data[6..]).write(&mut conn)?;
    let created = Cell::read(&mut conn)?;
    if created.cmd != cmd::CREATED2 {
        return Err(bad("oczekiwano CREATED2"));
    }
    conn.set_read_timeout(None)?;
    Ok((conn, circ, created.payload[..REPLY_LEN].to_vec()))
}

pub fn random_circ() -> u32 {
    getrandom::u32().expect("brak systemowego źródła losowości")
}

/// Polityka wyjścia i „DNS” węzła wyjściowego: znany jest tylko jeden serwer.
fn open_stream(target: &[u8], server_port: u16) -> io::Result<TcpStream> {
    if target != SERVER_HOST.as_bytes() {
        return Err(bad("adres zabroniony przez politykę wyjścia"));
    }
    let conn = TcpStream::connect((Ipv4Addr::LOCALHOST, server_port))?;
    conn.set_nodelay(true)?;
    Ok(conn)
}

/// Przekazuje odpowiedzi serwera do obwodu.
fn pump(mut server: TcpStream, stream: u16, back: Arc<Mutex<Back>>, ui: Console) {
    thread::spawn(move || {
        let mut buf = [0u8; MAX_DATA];
        loop {
            let n = server.read(&mut buf).unwrap_or(0);
            let msg = match n {
                0 => Relay::new(relay::END, stream, &[]),
                _ => Relay::new(relay::DATA, stream, &buf[..n]),
            };
            if back.lock().unwrap().originate(&msg, &ui).is_err() || n == 0 {
                return;
            }
        }
    });
}
