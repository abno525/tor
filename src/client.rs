//! Klient: buduje obwód węzeł po węźle, nakłada trzy warstwy i zdejmuje je z odpowiedzi.

use std::collections::VecDeque;
use std::fs;
use std::io;
use std::net::{Ipv4Addr, Shutdown, SocketAddrV4, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use x25519_dalek::PublicKey;

use crate::SERVER_HOST;
use crate::cell::{Cell, MAX_DATA, Relay, cmd, relay};
use crate::crypto::{ClientHandshake, HopKeys, ONIONSKIN_LEN, REPLY_LEN, unhex32};
use crate::relay::random_circ;
use crate::ui::{Console, Dir, Kind, Stage};

const AUTO_INTERVAL: Duration = Duration::from_secs(4);
const RETRY: Duration = Duration::from_secs(2);
const TIMEOUT: Duration = Duration::from_secs(8);

const SAMPLES: [&str; 5] = [
    "GET /pogoda?miasto=Krakow",
    "GET /wiadomosci",
    "POST /login uzytkownik=test haslo=tajne123",
    "GET /kurs?waluta=EUR",
    "POST /komentarz tresc=Pozdrowienia z symulacji",
];

pub enum Command {
    Send(String),
    ToggleAuto,
    Rebuild,
    /// Komórka z obwodu o podanym numerze (starsze obwody są ignorowane).
    Cell(u32, Box<Cell>),
    Closed(u32),
}

/// Węzeł, którego klient może użyć w obwodzie.
pub struct Node {
    pub name: &'static str,
    pub port: u16,
    pub key_file: PathBuf,
}

impl Node {
    /// Plik z kluczem publicznym zastępuje konsensus serwerów katalogowych.
    fn public_key(&self) -> io::Result<PublicKey> {
        let text = fs::read_to_string(&self.key_file)
            .map_err(|_| io::Error::other(format!("{} nie jest uruchomiony", self.name)))?;
        unhex32(&text)
            .map(PublicKey::from)
            .ok_or_else(|| io::Error::other(format!("uszkodzony klucz: {}", self.name)))
    }
}

pub fn key_file(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.pub"))
}

struct Circuit {
    conn: TcpStream,
    id: u32,
    hops: Vec<(&'static str, HopKeys)>,
    stream: u16,
    connected: bool,
    /// Odpowiedź może być podzielona na kilka komórek.
    incoming: Vec<u8>,
}

impl Drop for Circuit {
    fn drop(&mut self) {
        let _ = Cell::new(self.id, cmd::DESTROY, &[]).write(&mut self.conn);
        let _ = self.conn.shutdown(Shutdown::Both);
    }
}

impl Circuit {
    fn build(nodes: &[Node], ui: &Console) -> io::Result<Self> {
        let (guard, rest) = nodes.split_first().expect("obwód wymaga węzłów");
        let handshake = ClientHandshake::new(guard.public_key()?);
        let mut conn = TcpStream::connect((Ipv4Addr::LOCALHOST, guard.port))
            .map_err(|_| io::Error::other(format!("{} nie odpowiada", guard.name)))?;
        conn.set_nodelay(true)?;
        conn.set_read_timeout(Some(TIMEOUT))?;
        let id = random_circ();
        ui.log(Kind::Info, format!("Buduję obwód: CREATE2 → {}", guard.name));
        Cell::new(id, cmd::CREATE2, &handshake.onionskin()).write(&mut conn)?;
        let created = Cell::read(&mut conn)?;
        if created.cmd != cmd::CREATED2 {
            return Err(io::Error::other("oczekiwano CREATED2"));
        }
        let mut circuit = Self { conn, id, hops: vec![], stream: 0, connected: false, incoming: vec![] };
        circuit.add_hop(guard.name, handshake, &created.payload[..REPLY_LEN], ui)?;

        for node in rest {
            // EXTEND2 czyta tylko ostatni węzeł; wcześniejsze widzą szyfrogram.
            let handshake = ClientHandshake::new(node.public_key()?);
            let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, node.port);
            let mut data = Vec::with_capacity(6 + ONIONSKIN_LEN);
            data.extend(addr.ip().octets());
            data.extend(addr.port().to_be_bytes());
            data.extend(handshake.onionskin());
            ui.log(Kind::Info, format!("Przedłużam obwód: EXTEND2 → {}", node.name));
            circuit.send(&Relay::new(relay::EXTEND2, 0, &data), ui)?;
            let cell = Cell::read(&mut circuit.conn)
                .map_err(|_| io::Error::other(format!("{} nie odpowiada", node.name)))?;
            let reply = circuit.open(cell, ui)?;
            if reply.cmd != relay::EXTENDED2 {
                return Err(io::Error::other("oczekiwano EXTENDED2"));
            }
            circuit.add_hop(node.name, handshake, &reply.data, ui)?;
        }
        circuit.conn.set_read_timeout(None)?;
        Ok(circuit)
    }

    fn add_hop(
        &mut self,
        name: &'static str,
        hs: ClientHandshake,
        reply: &[u8],
        ui: &Console,
    ) -> io::Result<()> {
        let keys = hs
            .finish(reply)
            .ok_or_else(|| io::Error::other(format!("{name}: nie potwierdzono tożsamości węzła")))?;
        ui.log(Kind::Key, format!("{name}: uzgodniono klucz sesyjny {}", keys.fingerprint));
        self.hops.push((name, keys));
        let path: Vec<_> = self.hops.iter().map(|(n, k)| format!("{n} [{}]", k.fingerprint)).collect();
        ui.fact("Obwód", path.join(" → "));
        Ok(())
    }

    /// Nakłada warstwy od ostatniego węzła do pierwszego i wysyła komórkę.
    fn send(&mut self, msg: &Relay, ui: &Console) -> io::Result<()> {
        let mut payload = msg.encode();
        self.hops.last_mut().expect("pusty obwód").1.forward.seal(&mut payload);
        let mut stages = vec![Stage::plain("jawnie", msg.describe())];
        for (name, keys) in self.hops.iter_mut().rev() {
            keys.forward.apply(&mut payload);
            stages.push(Stage::hex(format!("+ {name}"), &payload));
        }
        ui.cell(Dir::Forward, stages);
        Cell { circ: self.id, cmd: cmd::RELAY, payload }.write(&mut self.conn)
    }

    /// Zdejmuje warstwy, aż któryś węzeł zostanie rozpoznany jako nadawca.
    fn open(&mut self, mut cell: Cell, ui: &Console) -> io::Result<Relay> {
        if cell.cmd != cmd::RELAY {
            return Err(io::Error::other("obwód zamknięty przez węzeł"));
        }
        let mut stages = vec![Stage::hex("odebrano", &cell.payload)];
        for (name, keys) in &mut self.hops {
            keys.backward.apply(&mut cell.payload);
            if keys.backward.recognize(&cell.payload) {
                let msg =
                    Relay::decode(&cell.payload).ok_or_else(|| io::Error::other("błędna komórka RELAY"))?;
                stages.push(Stage::plain(format!("− {name}"), msg.describe()));
                ui.cell(Dir::Back, stages);
                return Ok(msg);
            }
            stages.push(Stage::hex(format!("− {name}"), &cell.payload));
        }
        Err(io::Error::other("błędny skrót: odpowiedź została zmodyfikowana"))
    }

    fn begin(&mut self, ui: &Console) -> io::Result<()> {
        self.stream = self.stream.wrapping_add(1);
        self.connected = false;
        self.incoming.clear();
        ui.log(Kind::Info, format!("Otwieram strumień: BEGIN {SERVER_HOST}"));
        self.send(&Relay::new(relay::BEGIN, self.stream, SERVER_HOST.as_bytes()), ui)
    }

    fn receive(&mut self, cell: Cell, ui: &Console) -> io::Result<()> {
        let msg = self.open(cell, ui)?;
        if msg.stream != self.stream {
            return Ok(()); // spóźniona komórka zamkniętego strumienia
        }
        match msg.cmd {
            relay::CONNECTED => {
                self.connected = true;
                ui.log(Kind::Key, "Połączono z serwerem przez trzy węzły");
                ui.fact("Stan", "połączony");
            }
            relay::DATA => {
                self.incoming.extend(msg.data);
                while let Some(end) = self.incoming.iter().position(|&b| b == b'\n') {
                    let line: Vec<u8> = self.incoming.drain(..=end).collect();
                    ui.log(Kind::Back, format!("← {}", String::from_utf8_lossy(&line).trim_end()));
                }
            }
            relay::END => {
                self.connected = false;
                ui.log(Kind::Error, "Serwer docelowy jest niedostępny");
                ui.fact("Stan", "brak serwera, ponawiam");
            }
            _ => return Err(io::Error::other("nieoczekiwane polecenie RELAY")),
        }
        Ok(())
    }
}

pub fn run(nodes: Vec<Node>, tx: Sender<Command>, rx: Receiver<Command>, ui: Console) {
    let mut circuit: Option<Circuit> = None;
    let mut queue: VecDeque<String> = VecDeque::new();
    let mut auto = false;
    let mut sample = 0;
    let mut next_auto = Instant::now();
    let mut next_try = Instant::now();
    let mut last_error = String::new();
    ui.fact("Automat", "wyłączony");

    loop {
        let now = Instant::now();
        if now >= next_try {
            next_try = now + RETRY;
            let outcome = match &mut circuit {
                None => connect(&nodes, &tx, &ui).map(|c| circuit = Some(c)),
                Some(c) if !c.connected => c.begin(&ui),
                _ => Ok(()),
            };
            match outcome {
                Ok(()) => last_error.clear(),
                Err(e) => {
                    circuit = None;
                    // Czekając na węzły nie powtarzamy w kółko tego samego błędu.
                    let text = e.to_string();
                    if text != last_error {
                        ui.log(Kind::Error, format!("Brak obwodu: {text}; ponawiam co 2 s"));
                        last_error = text;
                    }
                    ui.fact("Stan", "oczekiwanie na węzły");
                }
            }
        }

        if let Some(c) = circuit.as_mut().filter(|c| c.connected) {
            if auto && queue.is_empty() && now >= next_auto {
                queue.push_back(SAMPLES[sample % SAMPLES.len()].to_string());
                sample += 1;
                next_auto = now + AUTO_INTERVAL;
            }
            while let Some(text) = queue.front() {
                let line = format!("{text}\n");
                if let Err(e) = c.send(&Relay::new(relay::DATA, c.stream, line.as_bytes()), &ui) {
                    ui.log(Kind::Error, format!("Wysyłanie nieudane: {e}"));
                    circuit = None;
                    break;
                }
                ui.log(Kind::Forward, format!("→ {text}"));
                queue.pop_front();
            }
        }

        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Command::Send(text)) => queue.push_back(text),
            Ok(Command::ToggleAuto) => {
                auto = !auto;
                ui.fact("Automat", if auto { "włączony" } else { "wyłączony" });
            }
            Ok(Command::Rebuild) => {
                ui.log(Kind::Info, "Rotacja: nowy obwód i nowe klucze");
                circuit = None;
                next_try = Instant::now();
            }
            Ok(Command::Cell(id, cell)) => {
                if let Some(c) = circuit.as_mut().filter(|c| c.id == id)
                    && let Err(e) = c.receive(*cell, &ui)
                {
                    ui.log(Kind::Error, format!("Obwód odrzucony: {e}"));
                    circuit = None;
                }
            }
            Ok(Command::Closed(id)) => {
                if circuit.as_ref().is_some_and(|c| c.id == id) {
                    ui.log(Kind::Error, "Obwód został przerwany");
                    circuit = None;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn connect(nodes: &[Node], tx: &Sender<Command>, ui: &Console) -> io::Result<Circuit> {
    let mut circuit = Circuit::build(nodes, ui)?;
    let (mut conn, id, tx) = (circuit.conn.try_clone()?, circuit.id, tx.clone());
    thread::spawn(move || {
        while let Ok(cell) = Cell::read(&mut conn) {
            if tx.send(Command::Cell(id, Box::new(cell))).is_err() {
                return;
            }
        }
        let _ = tx.send(Command::Closed(id));
    });
    circuit.begin(ui)?;
    Ok(circuit)
}

/// Najdłuższa wiadomość, która razem ze znakiem końca linii mieści się w jednej komórce.
pub const MAX_MESSAGE: usize = MAX_DATA - 1;
