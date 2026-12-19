# 3. Technologia wytwórcza i repozytorium projektu

Dokument zawiera informacje o wybranej technologii wytwórczej, potwierdzenie utworzenia repozytorium projektu, dane dostępowe dla prowadzącego oraz potwierdzenie utworzenia projektu w środowisku wytwórczym.

## 3.1. Wybór technologii wytwórczej

| Obszar | Wybór | Uzasadnienie |
|---|---|---|
| Język programowania | **Python 3.12** | Czytelna składnia, szybkie prototypowanie protokołu, bogata biblioteka standardowa do obsługi sieci. |
| Obsługa sieci | **`asyncio`** (biblioteka standardowa) | Asynchroniczna obsługa wielu połączeń TCP i obwodów jednocześnie w jednym procesie, bez wielowątkowości. |
| Szyfrowanie łączy | **`ssl`** (biblioteka standardowa, OpenSSL) | Zestawianie połączeń TLS między klientem a przekaźnikami. |
| Kryptografia | **`cryptography`** (PyCA) | Gotowe, audytowane implementacje X25519 (uzgadnianie kluczy ntor), Ed25519 (tożsamość), AES-128-CTR (warstwy cebuli), HMAC-SHA256 i HKDF. |
| Format komórek | **`struct`** (biblioteka standardowa) | Serializacja komórek o stałym rozmiarze do postaci binarnej. |
| Testy | **`pytest`**, `pytest-asyncio` | Testy jednostkowe (format komórek, kryptografia) i integracyjne (budowa obwodu na lokalnej sieci przekaźników). |
| Jakość kodu | **`ruff`**, **`mypy`** | Linter/formatter oraz statyczna kontrola typów. |
| Środowisko wytwórcze (IDE) | **Visual Studio Code** z rozszerzeniem Python | Debugowanie kodu asynchronicznego, integracja z Git. |
| Kontrola wersji | **Git**, hosting **GitHub** | Repozytorium projektu, historia zmian, zgłaszanie błędów (Issues). |
| Środowisko testowe sieci | **Docker Compose** | Uruchamianie wielu przekaźników, serwera katalogowego i klienta jako osobnych kontenerów na jednej maszynie. |

### Uzasadnienie wyboru

Celem projektu jest implementacja i demonstracja działania protokołu, a nie osiągnięcie wydajności produkcyjnej implementacji Tora (napisanej w C, a obecnie przepisywanej w Rust jako *Arti*). Python pozwala skupić się na logice protokołu — budowie obwodów, szyfrowaniu warstwowym i obsłudze komórek — przy zachowaniu czytelności kodu. Wykorzystanie biblioteki `cryptography` zamiast własnych implementacji prymitywów kryptograficznych eliminuje ryzyko błędów w tej warstwie.

Rozważane alternatywy:

- **Rust** — wysoka wydajność i bezpieczeństwo pamięci, ale znacznie dłuższy czas wytwarzania;
- **Go** — dobra obsługa współbieżności (gorutyny), lecz mniejsze doświadczenie zespołu z tym językiem;
- **C** — zgodność z oryginalną implementacją, ale wysokie ryzyko błędów zarządzania pamięcią.

## 3.2. Potwierdzenie utworzenia repozytorium projektu

Repozytorium projektu zostało utworzone w serwisie GitHub:

**Link:** <https://github.com/abno525/tor>

Klonowanie repozytorium:

```bash
git clone https://github.com/abno525/tor.git
```

Zrzut ekranu strony repozytorium:

![Repozytorium projektu w serwisie GitHub](img/repozytorium-github.png)

> *Do uzupełnienia: zrzut ekranu strony https://github.com/abno525/tor zapisany jako `docs/img/repozytorium-github.png`.*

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

W repozytorium utworzono szkielet projektu:

```
tor/
├── README.md
├── pyproject.toml          # konfiguracja projektu i zależności
├── docs/                   # dokumentacja projektowa
│   ├── 01-wstep.md
│   ├── 02-zalozenia-projektowe.md
│   └── 03-technologia-i-repozytorium.md
├── src/
│   └── tor/
│       └── __init__.py     # pakiet implementacji protokołu
└── tests/
    └── test_smoke.py       # test potwierdzający poprawność konfiguracji
```

Uruchomienie pustego projektu i testów:

```bash
python -m venv .venv
source .venv/bin/activate          # Windows: .venv\Scripts\activate
pip install -e ".[dev]"
pytest
```

Zrzut ekranu ze środowiska wytwórczego (Visual Studio Code z otwartym projektem i wynikiem testów):

![Projekt otwarty w środowisku wytwórczym](img/srodowisko-wytworcze.png)

> *Do uzupełnienia: zrzut ekranu VS Code z otwartym projektem i wynikiem `pytest` zapisany jako `docs/img/srodowisko-wytworcze.png`.*
