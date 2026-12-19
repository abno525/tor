# 3. Technologia wytwórcza i repozytorium projektu

Dokument zawiera informacje o wybranej technologii wytwórczej, potwierdzenie utworzenia repozytorium projektu, dane dostępowe dla prowadzącego oraz potwierdzenie utworzenia projektu w środowisku wytwórczym.

## 3.1. Wybór technologii wytwórczej

| Obszar | Wybór |
|---|---|
| Język programowania | *do ustalenia* |
| Środowisko wytwórcze (IDE) | **Zed** |
| Kontrola wersji | **Git** |
| Hosting repozytorium | **GitHub** |
| Dokumentacja | **Markdown** w repozytorium (katalog `docs/`) |

### Zakres implementacji

Projekt realizuje uproszczoną wersję protokołu w minimalnej konfiguracji: **jeden klient, trzy węzły (wejściowy, środkowy, wyjściowy) i jeden serwer docelowy**. Wszystkie elementy uruchamiane są na **jednym komputerze** jako osobne procesy nasłuchujące na różnych portach interfejsu lokalnego (`127.0.0.1`):

| Proces | Rola | Port (przykładowy) |
|---|---|---|
| Klient | Buduje obwód i wysyła wiadomości | — |
| Węzeł 1 | Węzeł wejściowy | 9001 |
| Węzeł 2 | Węzeł środkowy | 9002 |
| Węzeł 3 | Węzeł wyjściowy | 9003 |
| Serwer | Serwer docelowy — odbiera wiadomości i odpowiada | 8000 |

```
              jeden komputer (127.0.0.1)
Klient ───▶ Węzeł 1 ───▶ Węzeł 2 ───▶ Węzeł 3 ───▶ Serwer
            :9001        :9002        :9003        :8000
       3 warstwy   2 warstwy    1 warstwa    tekst jawny
```

### Wymagania wobec technologii implementacji

Niezależnie od wybranego języka, technologia implementacji musi zapewniać:

- obsługę gniazd TCP (klient i serwer),
- gotową bibliotekę kryptograficzną z wymianą kluczy Diffiego–Hellmana (np. X25519) i szyfrem symetrycznym (np. AES),
- możliwość uruchomienia kilku procesów (klient, trzy węzły, serwer) jednocześnie na jednym komputerze.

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

Prowadzący został zaproszony do repozytorium jako współpracownik (*collaborator*). Repozytorium jest publiczne, więc jego zawartość jest dostępna do odczytu również bez akceptacji zaproszenia.

| Pole | Wartość |
|---|---|
| Serwis | GitHub |
| Repozytorium | <https://github.com/abno525/tor> |
| Prowadzący | Łukasz Laszko (konto GitHub `LukaszLaszko-dev`) |
| Rola | *Collaborator* |
| Sposób nadania dostępu | *Settings → Collaborators → Add people* — zaproszenie oczekuje na akceptację (*Pending Invite*) |

Zrzut ekranu potwierdzający wysłanie zaproszenia:

![Dodanie prowadzącego do repozytorium](img/dostep-prowadzacy.png)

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

Zrzut ekranu ze środowiska wytwórczego (Zed) z otwartym projektem na gałęzi `main`:

![Projekt otwarty w środowisku wytwórczym Zed](img/srodowisko-wytworcze.png)
