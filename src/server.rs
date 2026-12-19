//! Serwer docelowy. Nie wie nic o Torze: zwykły TCP, jedna wiadomość na linię.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use crate::ui::{Console, Dir, Kind, Stage};

const MAX_LINE: u64 = 4096;

pub fn serve(listener: TcpListener, ui: Console) {
    for conn in listener.incoming().flatten() {
        let ui = ui.clone();
        thread::spawn(move || {
            let _ = handle(conn, &ui);
            ui.log(Kind::Info, "Połączenie zamknięte");
        });
    }
}

fn handle(mut conn: TcpStream, ui: &Console) -> std::io::Result<()> {
    let peer = conn.peer_addr()?;
    ui.fact("Połączenie od", format!("{peer} (węzeł wyjściowy)"));
    ui.log(Kind::Info, format!("Nowe połączenie od {peer}"));
    let mut reader = BufReader::new(conn.try_clone()?);
    let mut count = 0;
    loop {
        let mut raw = Vec::new();
        if reader.by_ref().take(MAX_LINE).read_until(b'\n', &mut raw)? == 0 {
            return Ok(());
        }
        let request = String::from_utf8_lossy(&raw).trim().to_string();
        count += 1;
        ui.cell(Dir::Forward, vec![Stage::plain("odebrano", request.clone())]);
        ui.log(Kind::Forward, format!("→ {request}"));
        let answer = respond(&request);
        ui.cell(Dir::Back, vec![Stage::plain("wysłano", answer.clone())]);
        ui.log(Kind::Back, format!("← {answer}"));
        ui.fact("Obsłużono", format!("{count} wiadomości w tym połączeniu"));
        conn.write_all(format!("{answer}\n").as_bytes())?;
    }
}

/// Wszystkie odpowiedzi są zmyślone.
fn respond(request: &str) -> String {
    let body = match request {
        r if r.starts_with("GET /pogoda") => "Krakow: 7 C, lekki deszcz (dane symulowane)",
        r if r.starts_with("GET /wiadomosci") => "3 nowe artykuly (dane symulowane)",
        r if r.starts_with("GET /kurs") => "EUR 4,21 PLN (dane symulowane)",
        r if r.starts_with("POST /") => "zapisano (symulacja)",
        _ => return format!("200 OK | echo: {request}"),
    };
    format!("200 OK | {body}")
}
