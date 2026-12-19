# Tor — implementacja protokołu trasowania cebulowego

Projekt implementujący uproszczoną wersję protokołu Tor (*The Onion Router*).

## Dokumentacja

1. [Wstęp](docs/01-wstep.md)
2. [Założenia projektowe](docs/02-zalozenia-projektowe.md)
3. [Technologia wytwórcza i repozytorium](docs/03-technologia-i-repozytorium.md)

## Uruchomienie

Wymagany jest [Rust](https://rustup.rs). Jedno polecenie buduje projekt i otwiera okno Konsole z pięcioma kartami:

```bash
./run.sh
```

Można też uruchomić każdą aplikację ręcznie, w osobnym terminalu otwartym w katalogu projektu (kolejność dowolna):

```bash
cargo run --bin serwer
cargo run --bin wezel3
cargo run --bin wezel2
cargo run --bin wezel1
cargo run --bin klient
```

Klient wysyła tylko to, co wpiszesz i zatwierdzisz klawiszem Enter.
`Tab` włącza i wyłącza automatyczne wiadomości przykładowe (domyślnie wyłączone), `F5` buduje nowy obwód, `Esc` kończy aplikację.

## Podgląd w Wiresharku

Interfejs: `lo` (Loopback). Filtr:

```
tcp.port in {8000, 9001, 9002, 9003} && tcp.len > 0
```

| Port | Odcinek | Co widać |
|---|---|---|
| 9001 | klient → węzeł 1 | komórki po 514 bajtów, 3 warstwy szyfrowania |
| 9002 | węzeł 1 → węzeł 2 | komórki po 514 bajtów, 2 warstwy |
| 9003 | węzeł 2 → węzeł 3 | komórki po 514 bajtów, 1 warstwa |
| 8000 | węzeł 3 → serwer | tekst jawny, jak w prawdziwym Torze bez HTTPS |

Pierwsze 5 bajtów komórki (numer obwodu i polecenie) jest jawne, a komórki `CREATE2`/`CREATED2`
zawierają klucze publiczne. W prawdziwym Torze ukrywa je dodatkowo TLS.

## Uproszczenia względem Tora

- Brak TLS między węzłami, serwerów katalogowych, SOCKS, `SENDME` i usług cebulowych.
- Klucze publiczne węzłów trafiają do katalogu `klucze/`, który zastępuje konsensus.
- Stała ścieżka, jeden obwód na połączenie TCP i jeden strumień naraz.
- Treść wiadomości i odpowiedzi serwera są symulowane. Szyfrowanie jest prawdziwe:
  uzgodnienie kluczy w stylu ntor (X25519, HMAC-SHA256), AES-128-CTR i skrót bieżący SHA-1.

To projekt edukacyjny, nie służy do ochrony prywatności.

Testy: `cargo test`
