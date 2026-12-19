# 3. Technologia wytwórcza i repozytorium projektu

Dokument zawiera informacje o wybranej technologii wytwórczej, potwierdzenie utworzenia repozytorium projektu, dane dostępowe dla prowadzącego oraz potwierdzenie utworzenia projektu w środowisku wytwórczym.

## 3.1. Wybór technologii wytwórczej

| Obszar | Wybór |
|---|---|
| Język programowania | *do ustalenia* |
| Środowisko wytwórcze (IDE) | *do ustalenia* |
| Kontrola wersji | **Git** |
| Hosting repozytorium | **GitHub** |
| Dokumentacja | **Markdown** w repozytorium (katalog `docs/`) |

### Wymagania wobec technologii implementacji

Niezależnie od wybranego języka, technologia implementacji musi zapewniać:

- obsługę wielu równoczesnych połączeń TCP (programowanie asynchroniczne lub wielowątkowe),
- obsługę połączeń TLS,
- dostęp do sprawdzonych implementacji prymitywów kryptograficznych wymaganych przez protokół: X25519 (uzgadnianie kluczy ntor), Ed25519 (tożsamość przekaźników i usług cebulowych), AES-128-CTR (warstwy szyfrowania), SHA-1/SHA-256, HMAC i HKDF — bez potrzeby implementowania ich samodzielnie,
- precyzyjną kontrolę nad binarnym formatem danych (komórki o stałym rozmiarze),
- możliwość pisania testów jednostkowych i integracyjnych,
- możliwość uruchomienia wielu instancji (klient, przekaźniki, serwer katalogowy) na jednej maszynie w celach testowych.

## 3.2. Potwierdzenie utworzenia repozytorium projektu

Repozytorium projektu zostało utworzone w serwisie GitHub:

**Link:** <https://github.com/abno525/tor>

Klonowanie repozytorium:

```bash
git clone https://github.com/abno525/tor.git
```

Zrzut ekranu strony repozytorium:

![Repozytorium projektu w serwisie GitHub](img/repozytorium-github.png)

## 3.3. Dane dostępowe dla prowadzącego

Prowadzący zostaje dodany do repozytorium jako współpracownik (*collaborator*) z uprawnieniami do odczytu.

| Pole | Wartość |
|---|---|
| Serwis | GitHub |
| Repozytorium | <https://github.com/abno525/tor> |
| Prowadzący | Łukasz Laszko (`lukasz.laszko@wat.edu.pl`) |
| Rola | **Read** (odpowiednik roli *Reporter* w GitLab) |
| Sposób nadania dostępu | *Settings → Collaborators → Add people* — zaproszenie wysłane na adres e-mail prowadzącego |

Zrzut ekranu potwierdzający wysłanie zaproszenia:

![Dodanie prowadzącego do repozytorium](img/dostep-prowadzacy.png)

> *Do uzupełnienia: zrzut ekranu z zakładki Settings → Collaborators zapisany jako `docs/img/dostep-prowadzacy.png`.*

## 3.4. Potwierdzenie utworzenia projektu w środowisku wytwórczym

W repozytorium utworzono pusty projekt zawierający dokumentację projektową:

```
tor/
├── README.md
└── docs/
    ├── 01-wstep.md
    ├── 02-zalozenia-projektowe.md
    ├── 03-technologia-i-repozytorium.md
    └── img/
```

Zrzut ekranu ze środowiska wytwórczego z otwartym projektem:

![Projekt otwarty w środowisku wytwórczym](img/srodowisko-wytworcze.png)

> *Do uzupełnienia: zrzut ekranu środowiska wytwórczego z otwartym projektem zapisany jako `docs/img/srodowisko-wytworcze.png`.*
