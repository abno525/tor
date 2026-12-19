//! Test całej sieci: prawdziwe gniazda TCP, porty wybrane przez system.

use std::net::{Ipv4Addr, TcpListener};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use ratatui::{Terminal, backend::TestBackend, style::Color};
use x25519_dalek::PublicKey;

use crate::client::{self, Command, Node};
use crate::ui::{Console, Update, View};
use crate::{crypto, relay, server};

fn listener() -> (TcpListener, u16) {
    let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = l.local_addr().unwrap().port();
    (l, port)
}

fn console() -> (Console, Receiver<Update>) {
    let (tx, rx) = mpsc::channel();
    (Console(tx), rx)
}

/// Rysuje ekran po każdym zdarzeniu, aż pojawi się szukany tekst.
fn wait_for(view: &mut View, rx: &Receiver<Update>, needle: &str) -> String {
    let mut terminal = Terminal::new(TestBackend::new(120, 34)).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut screen = String::new();
    while Instant::now() < deadline {
        if let Ok(update) = rx.recv_timeout(Duration::from_millis(100)) {
            view.apply(update);
            terminal.draw(|f| view.draw(f)).unwrap();
            screen = terminal.backend().to_string();
            if screen.contains(needle) {
                return screen;
            }
        }
    }
    panic!("nie znaleziono \"{needle}\" na ekranie:\n{screen}");
}

#[test]
fn message_crosses_the_network_and_only_exit_reads_it() {
    const SECRET: &str = "tajna-wiadomosc-42";
    let dir = std::env::temp_dir().join(format!("tor-sim-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let (server_listener, server_port) = listener();
    let (server_ui, server_rx) = console();
    thread::spawn(move || server::serve(server_listener, server_ui));

    let mut nodes = vec![];
    let mut screens = vec![];
    for name in ["wezel1", "wezel2", "wezel3"] {
        let (l, port) = listener();
        let key = crypto::random_secret();
        let key_file = client::key_file(&dir, name);
        std::fs::write(&key_file, crypto::hex(PublicKey::from(&key).as_bytes())).unwrap();
        let (ui, rx) = console();
        thread::spawn(move || relay::serve(l, key, server_port, ui));
        nodes.push(Node { name, port, key_file });
        screens.push((View::new(1, "węzeł", Color::White, 2, false), rx));
    }

    let (ui, client_rx) = console();
    let (tx, rx) = mpsc::channel();
    let client_tx = tx.clone();
    thread::spawn(move || client::run(nodes, client_tx, rx, ui));
    tx.send(Command::Send(SECRET.into())).unwrap();

    let mut client_view = View::new(0, "klient", Color::White, 4, true);
    let reply = format!("← 200 OK | echo: {SECRET}");
    let screen = wait_for(&mut client_view, &client_rx, &reply);
    println!("{screen}");
    let mut server_view = View::new(4, "serwer", Color::White, 1, false);
    wait_for(&mut server_view, &server_rx, SECRET);

    // Nowy obwód po rotacji też działa.
    tx.send(Command::Rebuild).unwrap();
    tx.send(Command::Send("po-rotacji".into())).unwrap();
    wait_for(&mut client_view, &client_rx, "← 200 OK | echo: po-rotacji");

    let mut seen = vec![];
    for (view, rx) in &mut screens {
        let mut all = String::new();
        for update in rx.try_iter() {
            let mut terminal = Terminal::new(TestBackend::new(120, 34)).unwrap();
            view.apply(update);
            terminal.draw(|f| view.draw(f)).unwrap();
            all = terminal.backend().to_string() + &all;
        }
        seen.push(all.contains(SECRET));
    }
    assert_eq!(seen, [false, false, true], "treść może odczytać tylko węzeł wyjściowy");
    std::fs::remove_dir_all(&dir).unwrap();
}
