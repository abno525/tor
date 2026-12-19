# 2. Założenia projektowe

Niniejszy dokument stanowi drugą część dokumentacji projektowej. Opisuje wymagania, założenia i ograniczenia **uproszczonej implementacji** protokołu Tor realizowanej w ramach projektu. Ogólny opis pełnego protokołu znajduje się w dokumencie `01-wstep.md`.

Projekt ma charakter dydaktyczny — jego celem jest pokazanie zasady działania trasowania cebulowego (obwód z trzech węzłów i szyfrowanie warstwowe) w minimalnej konfiguracji.

## Konfiguracja docelowa

Cała sieć uruchamiana jest na **jednym komputerze**. Każdy element to osobny proces nasłuchujący na własnym porcie interfejsu lokalnego (`127.0.0.1`):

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

## 2.1. Wymagania w stosunku do protokołu

### Wymagania funkcjonalne

| ID | Wymaganie |
|---|---|
| WF-1 | Klient buduje obwód przez trzy węzły w stałej kolejności: węzeł 1 → węzeł 2 → węzeł 3. |
| WF-2 | Klient uzgadnia z każdym węzłem osobny klucz sesyjny. |
| WF-3 | Klient szyfruje wiadomość trzema warstwami (kolejno kluczem węzła 3, 2 i 1). |
| WF-4 | Każdy węzeł zdejmuje jedną warstwę szyfrowania i przekazuje dane do następnego węzła. |
| WF-5 | Węzeł 3 (wyjściowy) przekazuje odszyfrowaną wiadomość do serwera docelowego przez TCP. |
| WF-6 | Odpowiedź serwera wraca tą samą drogą — każdy węzeł dodaje swoją warstwę, a klient zdejmuje wszystkie trzy. |
| WF-7 | Klient może wysłać przez zbudowany obwód wiele wiadomości. |
| WF-8 | Klient lub węzeł może zamknąć obwód. |

### Wymagania niefunkcjonalne

| ID | Wymaganie |
|---|---|
| WN-1 | Każdy węzeł zna tylko poprzedni i następny element obwodu; żaden węzeł nie zna jednocześnie klienta i serwera docelowego. |
| WN-2 | Węzły 1 i 2 nie widzą treści wiadomości (widzą tylko dane zaszyfrowane). |
| WN-3 | Dane przesyłane są w komórkach o stałym rozmiarze. |
| WN-4 | Każdy element (klient, węzeł, serwer) uruchamiany jest jako osobny proces z portem podawanym w konfiguracji. |
| WN-5 | Działanie programu można prześledzić w logach (np. który węzeł przekazał komórkę i dokąd). |

## 2.2. Założenia w stosunku do protokołu

1. **Stała topologia.** Sieć ma dokładnie jednego klienta, trzy węzły i jeden serwer docelowy. Nie ma wyboru ścieżki — kolejność węzłów jest z góry ustalona.
2. **Konfiguracja statyczna.** Adresy IP, porty i klucze publiczne węzłów klient odczytuje z pliku konfiguracyjnego. Nie ma serwerów katalogowych ani konsensusu.
3. **Uzgadnianie kluczy.** Klucz sesyjny z każdym węzłem ustalany jest metodą Diffiego–Hellmana (np. X25519); kolejne węzły dołączane są do obwodu przez już zestawiony fragment obwodu (jak w Tor).
4. **Szyfrowanie symetryczne.** Warstwy cebuli szyfrowane są szyfrem symetrycznym (np. AES w trybie CTR).
5. **Transport TCP.** Połączenia między wszystkimi elementami to zwykłe połączenia TCP.
6. **Jeden obwód.** Klient utrzymuje jeden obwód na raz.
7. **Jeden komputer.** Wszystkie procesy działają na jednym komputerze i komunikują się przez interfejs lokalny (`127.0.0.1`); poszczególne elementy rozróżniane są numerem portu.
8. **Przeciwnik.** Zakłada się obserwatora pojedynczego łącza lub pojedynczego węzła; ochrona przed silniejszym przeciwnikiem nie jest celem projektu.

## 2.3. Ograniczenia protokołu

1. **Brak anonimowości w praktyce.** Wszystkie elementy działają na jednym komputerze pod tym samym adresem IP, a trasa jest stała — projekt pokazuje mechanizm, a nie zapewnia realnej anonimowości. Ukrywanie „adresów” sprowadza się do tego, że węzeł zna tylko porty sąsiednich elementów.
2. **Brak TLS między węzłami.** Łącza nie są dodatkowo szyfrowane, więc nagłówki komórek (np. identyfikator obwodu) są widoczne.
3. **Brak ochrony przed korelacją czasową.** Obserwator łącza klienta i łącza serwera może powiązać ruch po czasie i rozmiarze.
4. **Węzeł wyjściowy widzi treść.** Między węzłem 3 a serwerem wiadomość jest przesyłana jawnie.
5. **Brak odporności na awarie.** Zatrzymanie dowolnego procesu przerywa działanie całego obwodu; nie ma węzłów zapasowych.
6. **Brak rzeczywistej sieci.** Ruch nie opuszcza komputera, więc opóźnienia i zachowanie połączeń nie odpowiadają działaniu w prawdziwej sieci.
7. **Uproszczona integralność.** Wykrywanie modyfikacji komórek jest uproszczone lub pominięte.
8. **Pominięte elementy pełnego Tora:** serwery katalogowe, wybór ścieżki, wiele obwodów i strumieni, kontrola przepływu, usługi cebulowe (`.onion`), mosty i transporty wtykowe, obsługa SOCKS i DNS.
9. **Wydajność.** Projekt nie jest optymalizowany pod kątem przepustowości ani opóźnień.
