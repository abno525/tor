//! Komórki o stałym rozmiarze 514 bajtów, jedyna jednostka danych między węzłami.

use std::io::{self, Read, Write};
use std::ops::Range;

pub const CELL_LEN: usize = 514;
pub const PAYLOAD_LEN: usize = 509;
const RELAY_HEADER: usize = 11;
pub const MAX_DATA: usize = PAYLOAD_LEN - RELAY_HEADER;

pub const RECOGNIZED_RANGE: Range<usize> = 1..3;
pub const DIGEST_RANGE: Range<usize> = 5..9;

/// Polecenia komórek (wartości z tor-spec).
pub mod cmd {
    pub const RELAY: u8 = 3;
    pub const DESTROY: u8 = 4;
    pub const CREATE2: u8 = 10;
    pub const CREATED2: u8 = 11;
}

/// Polecenia wewnątrz zaszyfrowanych komórek RELAY.
pub mod relay {
    pub const BEGIN: u8 = 1;
    pub const DATA: u8 = 2;
    pub const END: u8 = 3;
    pub const CONNECTED: u8 = 4;
    pub const EXTEND2: u8 = 14;
    pub const EXTENDED2: u8 = 15;

    pub fn name(cmd: u8) -> &'static str {
        match cmd {
            BEGIN => "BEGIN",
            DATA => "DATA",
            END => "END",
            CONNECTED => "CONNECTED",
            EXTEND2 => "EXTEND2",
            EXTENDED2 => "EXTENDED2",
            _ => "?",
        }
    }
}

/// circ_id (4) | polecenie (1) | dane (509)
pub struct Cell {
    pub circ: u32,
    pub cmd: u8,
    pub payload: [u8; PAYLOAD_LEN],
}

impl Cell {
    pub fn new(circ: u32, cmd: u8, data: &[u8]) -> Self {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[..data.len()].copy_from_slice(data);
        Self { circ, cmd, payload }
    }

    pub fn write(&self, to: &mut impl Write) -> io::Result<()> {
        let mut raw = [0u8; CELL_LEN];
        raw[..4].copy_from_slice(&self.circ.to_be_bytes());
        raw[4] = self.cmd;
        raw[5..].copy_from_slice(&self.payload);
        to.write_all(&raw)
    }

    pub fn read(from: &mut impl Read) -> io::Result<Self> {
        let mut raw = [0u8; CELL_LEN];
        from.read_exact(&mut raw)?;
        Ok(Self {
            circ: u32::from_be_bytes(raw[..4].try_into().unwrap()),
            cmd: raw[4],
            payload: raw[5..].try_into().unwrap(),
        })
    }
}

/// Treść komórki RELAY:
/// polecenie (1) | recognized (2) | strumień (2) | skrót (4) | długość (2) | dane (498)
pub struct Relay {
    pub cmd: u8,
    pub stream: u16,
    pub data: Vec<u8>,
}

impl Relay {
    pub fn new(cmd: u8, stream: u16, data: &[u8]) -> Self {
        assert!(data.len() <= MAX_DATA);
        Self { cmd, stream, data: data.to_vec() }
    }

    pub fn encode(&self) -> [u8; PAYLOAD_LEN] {
        let mut p = [0u8; PAYLOAD_LEN];
        p[0] = self.cmd;
        p[3..5].copy_from_slice(&self.stream.to_be_bytes());
        p[9..11].copy_from_slice(&(self.data.len() as u16).to_be_bytes());
        p[RELAY_HEADER..][..self.data.len()].copy_from_slice(&self.data);
        p
    }

    pub fn decode(p: &[u8; PAYLOAD_LEN]) -> Option<Self> {
        let len = u16::from_be_bytes([p[9], p[10]]) as usize;
        Some(Self {
            cmd: p[0],
            stream: u16::from_be_bytes([p[3], p[4]]),
            data: p[RELAY_HEADER..].get(..len)?.to_vec(),
        })
    }

    /// Czytelny opis, np. `DATA "GET /pogoda"`.
    pub fn describe(&self) -> String {
        let name = relay::name(self.cmd);
        match self.cmd {
            relay::DATA | relay::BEGIN | relay::END if !self.data.is_empty() => {
                format!("{name} \"{}\"", String::from_utf8_lossy(&self.data).trim_end())
            }
            _ => name.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cell_has_the_same_size() {
        for data in [&b""[..], b"x", &[7u8; MAX_DATA]] {
            let payload = Relay::new(relay::DATA, 5, data).encode();
            let mut raw = Vec::new();
            Cell { circ: 9, cmd: cmd::RELAY, payload }.write(&mut raw).unwrap();
            assert_eq!(raw.len(), CELL_LEN);
            let back = Relay::decode(&Cell::read(&mut &raw[..]).unwrap().payload).unwrap();
            assert_eq!((back.stream, &back.data[..]), (5, data));
        }
    }

    #[test]
    fn bogus_length_is_rejected() {
        let mut p = [0u8; PAYLOAD_LEN];
        p[9..11].copy_from_slice(&u16::MAX.to_be_bytes());
        assert!(Relay::decode(&p).is_none());
    }
}
