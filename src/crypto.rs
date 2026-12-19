//! Kryptografia obwodu: uzgodnienie kluczy w stylu ntor oraz warstwy cebuli.

use aes::Aes128;
use ctr::cipher::{KeyIvInit, StreamCipher};
use hkdf::Hkdf;
use hmac::{Hmac, KeyInit, Mac};
use sha1::{Digest, Sha1};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::cell::{DIGEST_RANGE, PAYLOAD_LEN, RECOGNIZED_RANGE};

const PROTOID: &[u8] = b"ntor-curve25519-sha256-1";

/// Długość danych w CREATE2: ID węzła (20) | klucz węzła B (32) | klucz efemeryczny X (32).
pub const ONIONSKIN_LEN: usize = 84;
/// Długość danych w CREATED2: klucz efemeryczny Y (32) | AUTH (32).
pub const REPLY_LEN: usize = 64;

pub fn random_secret() -> StaticSecret {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("brak systemowego źródła losowości");
    StaticSecret::from(bytes)
}

/// Identyfikator węzła: skrót jego klucza publicznego.
pub fn node_id(public: &PublicKey) -> [u8; 20] {
    Sha256::digest(public.as_bytes())[..20].try_into().unwrap()
}

fn hmac(tag: &str, data: &[u8]) -> Hmac<Sha256> {
    let key = [PROTOID, tag.as_bytes()].concat();
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&key).unwrap();
    mac.update(data);
    mac
}

/// Szyfr strumieniowy i skrót bieżący dla jednego kierunku transmisji.
/// Stan obu przesuwa się z każdą komórką, więc kolejność komórek ma znaczenie.
pub struct Layer {
    cipher: ctr::Ctr128BE<Aes128>,
    digest: Sha1,
}

impl Layer {
    fn new(key: &[u8], digest_seed: &[u8]) -> Self {
        Self {
            // Jak w Torze: IV = 0, bo każdy klucz jest używany tylko w jednym obwodzie.
            cipher: ctr::Ctr128BE::<Aes128>::new_from_slices(key, &[0u8; 16]).unwrap(),
            digest: Sha1::new_with_prefix(digest_seed),
        }
    }

    /// Nakłada lub zdejmuje warstwę (w trybie CTR to ta sama operacja).
    pub fn apply(&mut self, payload: &mut [u8; PAYLOAD_LEN]) {
        self.cipher.apply_keystream(payload);
    }

    /// Wpisuje skrót bieżący do komórki przed jej zaszyfrowaniem.
    pub fn seal(&mut self, payload: &mut [u8; PAYLOAD_LEN]) {
        payload[DIGEST_RANGE].fill(0);
        self.digest.update(&payload[..]);
        let sum = self.digest.clone().finalize();
        payload[DIGEST_RANGE].copy_from_slice(&sum[..4]);
    }

    /// Sprawdza, czy komórka po zdjęciu warstwy jest przeznaczona dla nas.
    pub fn recognize(&mut self, payload: &[u8; PAYLOAD_LEN]) -> bool {
        if payload[RECOGNIZED_RANGE] != [0, 0] {
            return false;
        }
        let mut zeroed = *payload;
        zeroed[DIGEST_RANGE].fill(0);
        let next = self.digest.clone().chain_update(zeroed);
        if next.clone().finalize()[..4] != payload[DIGEST_RANGE] {
            return false;
        }
        self.digest = next;
        true
    }
}

/// Klucze sesyjne współdzielone przez klienta i jeden węzeł.
pub struct HopKeys {
    pub forward: Layer,
    pub backward: Layer,
    /// Skrót kluczy do porównania na ekranach; nie pozwala ich odtworzyć.
    pub fingerprint: String,
}

fn derive(secret_input: &[u8]) -> HopKeys {
    let salt = [PROTOID, b":key_extract"].concat();
    let info = [PROTOID, b":key_expand"].concat();
    let mut okm = [0u8; 72];
    Hkdf::<Sha256>::new(Some(&salt), secret_input).expand(&info, &mut okm).unwrap();
    // Df (20) | Db (20) | Kf (16) | Kb (16), układ jak w tor-spec.
    HopKeys {
        forward: Layer::new(&okm[40..56], &okm[..20]),
        backward: Layer::new(&okm[56..72], &okm[20..40]),
        fingerprint: hex(&Sha256::digest(okm)[..4]),
    }
}

fn secret_input(
    xy: &[u8; 32],
    xb: &[u8; 32],
    id: &[u8; 20],
    b: &PublicKey,
    x: &PublicKey,
    y: &PublicKey,
) -> Vec<u8> {
    [&xy[..], xb, id, b.as_bytes(), x.as_bytes(), y.as_bytes(), PROTOID].concat()
}

fn auth_mac(secret: &[u8], id: &[u8; 20], b: &PublicKey, x: &PublicKey, y: &PublicKey) -> Hmac<Sha256> {
    let verify = hmac(":verify", secret).finalize().into_bytes();
    let input = [&verify[..], id, b.as_bytes(), y.as_bytes(), x.as_bytes(), PROTOID, b"Server"];
    hmac(":mac", &input.concat())
}

/// Strona klienta w trakcie uzgadniania klucza z jednym węzłem.
pub struct ClientHandshake {
    secret: StaticSecret,
    public: PublicKey,
    node: PublicKey,
    id: [u8; 20],
}

impl ClientHandshake {
    pub fn new(node: PublicKey) -> Self {
        let secret = random_secret();
        Self { public: PublicKey::from(&secret), id: node_id(&node), secret, node }
    }

    pub fn onionskin(&self) -> Vec<u8> {
        [&self.id[..], self.node.as_bytes(), self.public.as_bytes()].concat()
    }

    /// Weryfikuje odpowiedź. `None` oznacza, że węzeł nie posiada oczekiwanego klucza.
    pub fn finish(self, reply: &[u8]) -> Option<HopKeys> {
        let y = PublicKey::from(<[u8; 32]>::try_from(reply.get(..32)?).ok()?);
        let xy = self.secret.diffie_hellman(&y);
        let xb = self.secret.diffie_hellman(&self.node);
        if !xy.was_contributory() || !xb.was_contributory() {
            return None;
        }
        let (id, b, x) = (&self.id, &self.node, &self.public);
        let secret = secret_input(xy.as_bytes(), xb.as_bytes(), id, b, x, &y);
        auth_mac(&secret, id, b, x, &y).verify_slice(reply.get(32..REPLY_LEN)?).ok()?;
        Some(derive(&secret))
    }
}

/// Strona węzła: odpowiada na CREATE2 i wyprowadza te same klucze.
pub fn node_handshake(node: &StaticSecret, skin: &[u8]) -> Option<(Vec<u8>, HopKeys)> {
    let b = PublicKey::from(node);
    let id = node_id(&b);
    if skin.len() < ONIONSKIN_LEN || skin[..20] != id || skin[20..52] != *b.as_bytes() {
        return None;
    }
    let x = PublicKey::from(<[u8; 32]>::try_from(&skin[52..ONIONSKIN_LEN]).ok()?);
    let ephemeral = random_secret();
    let y = PublicKey::from(&ephemeral);
    let xy = ephemeral.diffie_hellman(&x);
    let xb = node.diffie_hellman(&x);
    if !xy.was_contributory() || !xb.was_contributory() {
        return None;
    }
    let secret = secret_input(xy.as_bytes(), xb.as_bytes(), &id, &b, &x, &y);
    let auth = auth_mac(&secret, &id, &b, &x, &y).finalize().into_bytes();
    Some(([&y.as_bytes()[..], &auth].concat(), derive(&secret)))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex32(text: &str) -> Option<[u8; 32]> {
    let text = text.trim();
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::{Relay, relay};

    fn pair() -> (HopKeys, HopKeys) {
        let node = random_secret();
        let hs = ClientHandshake::new(PublicKey::from(&node));
        let (reply, node_keys) = node_handshake(&node, &hs.onionskin()).unwrap();
        (hs.finish(&reply).unwrap(), node_keys)
    }

    #[test]
    fn handshake_agrees_and_is_fresh() {
        let (a, b) = pair();
        assert_eq!(a.fingerprint, b.fingerprint);
        assert_ne!(a.fingerprint, pair().0.fingerprint);
    }

    #[test]
    fn handshake_rejects_impostor_and_altered_reply() {
        let (real, fake) = (random_secret(), random_secret());
        let hs = ClientHandshake::new(PublicKey::from(&real));
        assert!(node_handshake(&fake, &hs.onionskin()).is_none());
        let (mut reply, _) = node_handshake(&real, &hs.onionskin()).unwrap();
        reply[40] ^= 1;
        assert!(hs.finish(&reply).is_none());
    }

    #[test]
    fn three_layers_peel_one_at_a_time() {
        let mut hops: Vec<_> = (0..3).map(|_| pair()).collect();
        for n in 0..5 {
            let text = format!("wiadomość {n}");
            let mut p = Relay::new(relay::DATA, 1, text.as_bytes()).encode();
            hops[2].0.forward.seal(&mut p);
            for (client, _) in hops.iter_mut().rev() {
                client.forward.apply(&mut p);
            }
            for (i, (_, node)) in hops.iter_mut().enumerate() {
                assert!(!p.windows(text.len()).any(|w| w == text.as_bytes()));
                node.forward.apply(&mut p);
                assert_eq!(node.forward.recognize(&p), i == 2);
            }
            assert_eq!(Relay::decode(&p).unwrap().data, text.as_bytes());
        }
    }

    #[test]
    fn tampering_is_detected() {
        let (mut client, mut node) = pair();
        let mut p = Relay::new(relay::DATA, 1, b"przelej 10 zl").encode();
        client.forward.seal(&mut p);
        client.forward.apply(&mut p);
        p[20] ^= 1;
        node.forward.apply(&mut p);
        assert!(!node.forward.recognize(&p));
    }
}
