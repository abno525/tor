# 2. Założenia projektowe

Niniejszy dokument stanowi drugą część dokumentacji projektowej. Opisuje wymagania, założenia i ograniczenia **uproszczonej implementacji** protokołu Tor realizowanej w ramach projektu. Ogólny opis pełnego protokołu znajduje się w dokumencie `01-wstep.md`.

Projekt ma charakter dydaktyczny — jego celem jest pokazanie zasady działania trasowania cebulowego (obwód z trzech węzłów i szyfrowanie warstwowe) w minimalnej konfiguracji.

## Konfiguracja docelowa

Sieć składa się z pięciu komputerów (po jednym na każdą rolę):

| Komputer | Rola |
|---|---|
| PC 1 | **Klient** — buduje obwód i wysyła wiadomości |
| PC 2 | **Węzeł 1 (wejściowy)** |
| PC 3 | **Węzeł 2 (środkowy)** |
| PC 4 | **Węzeł 3 (wyjściowy)** |
| PC 5 | **Serwer docelowy** — odbiera wiadomości i odpowiada |

```
PC 1        PC 2         PC 3         PC 4         PC 5
Klient ───▶ Węzeł 1 ───▶ Węzeł 2 ───▶ Węzeł 3 ───▶ Serwer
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
| WN-1 | Żaden węzeł nie zna jednocześnie adresu klienta i adresu serwera docelowego. |
| WN-2 | Węzły 1 i 2 nie widzą treści wiadomości (widzą tylko dane zaszyfrowane). |
| WN-3 | Dane przesyłane są w komórkach o stałym rozmiarze. |
| WN-4 | Każdy element (klient, węzeł, serwer) uruchamiany jest jako osobny program z adresem i portem podawanym w konfiguracji. |
| WN-5 | Działanie programu można prześledzić w logach (np. który węzeł przekazał komórkę i dokąd). |

## 2.2. Założenia w stosunku do protokołu

1. **Stała topologia.** Sieć ma dokładnie jednego klienta, trzy węzły i jeden serwer docelowy. Nie ma wyboru ścieżki — kolejność węzłów jest z góry ustalona.
2. **Konfiguracja statyczna.** Adresy IP, porty i klucze publiczne węzłów klient odczytuje z pliku konfiguracyjnego. Nie ma serwerów katalogowych ani konsensusu.
3. **Uzgadnianie kluczy.** Klucz sesyjny z każdym węzłem ustalany jest metodą Diffiego–Hellmana (np. X25519); kolejne węzły dołączane są do obwodu przez już zestawiony fragment obwodu (jak w Tor).
4. **Szyfrowanie symetryczne.** Warstwy cebuli szyfrowane są szyfrem symetrycznym (np. AES w trybie CTR).
5. **Transport TCP.** Połączenia między wszystkimi elementami to zwykłe połączenia TCP.
6. **Jeden obwód.** Klient utrzymuje jeden obwód na raz.
7. **Sieć lokalna.** Komputery znajdują się w jednej sieci i widzą się nawzajem bez NAT ani zapory.
8. **Przeciwnik.** Zakłada się obserwatora pojedynczego łącza lub pojedynczego węzła; ochrona przed silniejszym przeciwnikiem nie jest celem projektu.

## 2.3. Ograniczenia protokołu

1. **Brak anonimowości w praktyce.** Przy jednym kliencie i stałej trasie każdy obserwator wie, kto korzysta z sieci — projekt pokazuje mechanizm, a nie zapewnia realnej anonimowości.
2. **Brak TLS między węzłami.** Łącza nie są dodatkowo szyfrowane, więc nagłówki komórek (np. identyfikator obwodu) są widoczne.
3. **Brak ochrony przed korelacją czasową.** Obserwator łącza klienta i łącza serwera może powiązać ruch po czasie i rozmiarze.
4. **Węzeł wyjściowy widzi treść.** Między węzłem 3 a serwerem wiadomość jest przesyłana jawnie.
5. **Brak odporności na awarie.** Awaria dowolnego komputera przerywa działanie całego obwodu; nie ma węzłów zapasowych.
6. **Uproszczona integralność.** Wykrywanie modyfikacji komórek jest uproszczone lub pominięte.
7. **Pominięte elementy pełnego Tora:** serwery katalogowe, wybór ścieżki, wiele obwodów i strumieni, kontrola przepływu, usługi cebulowe (`.onion`), mosty i transporty wtykowe, obsługa SOCKS i DNS.
8. **Wydajność.** Projekt nie jest optymalizowany pod kątem przepustowości ani opóźnień.
