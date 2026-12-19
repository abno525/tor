//! Uproszczona sieć Tor na jednym komputerze: klient, trzy węzły i serwer.

mod cell;
mod client;
mod crypto;
mod relay;
mod server;
#[cfg(test)]
mod tests;
mod ui;

use std::error::Error;
use std::fs;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::mpsc;
use std::thread;

use ratatui::style::Color;
use x25519_dalek::PublicKey;

use ui::{Console, Kind, View};

/// Nazwa serwera docelowego; rozwiązuje ją dopiero węzeł wyjściowy.
pub const SERVER_HOST: &str = "serwer.sim:8000";
const SERVER_PORT: u16 = 8000;
const KEY_DIR: &str = "klucze";

struct Role {
    arg: &'static str,
    position: usize,
    port: u16,
    title: &'static str,
    color: Color,
    hidden: &'static str,
}

const NODES: [Role; 3] = [
    Role {
        arg: "wezel1",
        position: 1,
        port: 9001,
        title: " WĘZEŁ 1 · wejściowy (guard) · 127.0.0.1:9001 ",
        color: Color::LightRed,
        hidden: "serwera docelowego i treści",
    },
    Role {
        arg: "wezel2",
        position: 2,
        port: 9002,
        title: " WĘZEŁ 2 · środkowy (middle) · 127.0.0.1:9002 ",
        color: Color::LightYellow,
        hidden: "klienta, serwera docelowego i treści",
    },
    Role {
        arg: "wezel3",
        position: 3,
        port: 9003,
        title: " WĘZEŁ 3 · wyjściowy (exit) · 127.0.0.1:9003 ",
        color: Color::LightBlue,
        hidden: "klienta",
    },
];

/// Uruchamia jedną z pięciu aplikacji. Opcja `--bez-ui` wypisuje dziennik zamiast ekranu.
pub fn start(role: &str) -> Result<(), Box<dyn Error>> {
    let plain = std::env::args().any(|a| a == "--bez-ui");

    let (tx, updates) = mpsc::channel();
    let console = Console(tx);
    let dir = Path::new(KEY_DIR);
    let mut commands = None;

    let view = match role {
        "klient" => {
            let nodes = NODES
                .iter()
                .map(|n| client::Node { name: n.arg, port: n.port, key_file: client::key_file(dir, n.arg) })
                .collect();
            let (cmd_tx, cmd_rx) = mpsc::channel();
            commands = Some(cmd_tx.clone());
            thread::spawn(move || client::run(nodes, cmd_tx, cmd_rx, console));
            View::new(0, " KLIENT · zna całą ścieżkę ", Color::LightGreen, 4, true)
        }
        "serwer" => {
            let listener = listen(SERVER_PORT)?;
            console.fact("Nie zna", "klienta, węzła 1 ani węzła 2");
            console.log(Kind::Info, "Serwer nasłuchuje");
            thread::spawn(move || server::serve(listener, console));
            View::new(4, " SERWER DOCELOWY · 127.0.0.1:8000 ", Color::LightMagenta, 1, false)
        }
        other => {
            let node = NODES.iter().find(|n| n.arg == other).ok_or("nieznana rola")?;
            let listener = listen(node.port)?;
            let key = crypto::random_secret();
            let public = PublicKey::from(&key);
            fs::create_dir_all(dir)?;
            fs::write(client::key_file(dir, node.arg), crypto::hex(public.as_bytes()))?;
            console.fact("Nie zna", node.hidden);
            console.fact("Klucz publiczny", crypto::hex(&public.as_bytes()[..8]) + "…");
            console.log(Kind::Info, "Węzeł nasłuchuje");
            thread::spawn(move || relay::serve(listener, key, SERVER_PORT, console));
            View::new(node.position, node.title, node.color, 2, false)
        }
    };

    if plain {
        ui::run_plain(updates);
    } else {
        ui::run(view, updates, commands)?;
    }
    Ok(())
}

fn listen(port: u16) -> Result<TcpListener, String> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .map_err(|e| format!("Nie można otworzyć portu {port}: {e}"))
}
