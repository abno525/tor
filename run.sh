#!/usr/bin/env bash
# Otwiera jedno okno Konsole z pięcioma kartami: klient, trzy węzły i serwer.
set -euo pipefail
cd "$(dirname "$0")"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cargo build --release
bin="$PWD/target/release"

if ! command -v konsole >/dev/null; then
    echo "Brak Konsole. Uruchom w osobnych terminalach: $bin/{serwer,wezel3,wezel2,wezel1,klient}"
    exit 1
fi

tabs=$(mktemp)
trap 'rm -f "$tabs"' EXIT
cat > "$tabs" <<TABS
title: Klient;; workdir: $PWD;; command: $bin/klient
title: Węzeł 1 (wejściowy);; workdir: $PWD;; command: $bin/wezel1
title: Węzeł 2 (środkowy);; workdir: $PWD;; command: $bin/wezel2
title: Węzeł 3 (wyjściowy);; workdir: $PWD;; command: $bin/wezel3
TABS
# Serwer przez -e: bez tego Konsole dokłada szóstą, pustą kartę. Trafia na koniec.
konsole --separate --hold --workdir "$PWD" --tabs-from-file "$tabs" \
    -p tabtitle=Serwer -p TerminalColumns=110 -p TerminalRows=32 -e "$bin/serwer"
