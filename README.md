# Tor — implementacja protokołu trasowania cebulowego

Projekt implementujący uproszczoną wersję protokołu Tor (*The Onion Router*) w języku Python.

## Dokumentacja

1. [Wstęp](docs/01-wstep.md)
2. [Założenia projektowe](docs/02-zalozenia-projektowe.md)
3. [Technologia wytwórcza i repozytorium](docs/03-technologia-i-repozytorium.md)

## Uruchomienie

```bash
python -m venv .venv
source .venv/bin/activate          # Windows: .venv\Scripts\activate
pip install -e ".[dev]"
pytest
```
