# 1. Wstęp

## 1.1. Ogólny wstęp do dokumentacji projektowej

Niniejsza dokumentacja projektowa opisuje protokół **Tor** (*The Onion Router*) — protokół warstwy nakładkowej (ang. *overlay network*) zapewniający anonimową komunikację w sieci Internet. Celem dokumentu jest przedstawienie problemu, który protokół rozwiązuje, jego ogólnej zasady działania oraz założeń, wymagań i ograniczeń, którymi kierowano się przy jego projektowaniu.

Dokumentacja składa się z dwóch części:

1. **Wstęp** (niniejszy dokument) — uzasadnienie potrzeby stosowania protokołu oraz jego ogólny opis.
2. **Założenia projektowe** (`02-zalozenia-projektowe.md`) — wymagania stawiane protokołowi, przyjęte założenia oraz ograniczenia.

Dokument przeznaczony jest dla osób znających podstawy sieci komputerowych (model TCP/IP, TLS) oraz kryptografii (szyfrowanie symetryczne i asymetryczne, wymiana kluczy Diffiego–Hellmana). Szczegółowa specyfikacja binarnego formatu komunikatów wykracza poza zakres tej części i jest zawarta w oficjalnej specyfikacji projektu Tor (*tor-spec*).

### Słownik pojęć

| Pojęcie | Znaczenie |
|---|---|
| **Przekaźnik (relay, OR — *onion router*)** | Węzeł sieci Tor przekazujący ruch innych użytkowników. |
| **Klient (OP — *onion proxy*)** | Oprogramowanie użytkownika budujące obwody i przesyłające nimi ruch aplikacji. |
| **Obwód (circuit)** | Ścieżka przez kilka (domyślnie trzy) przekaźników, zestawiana przez klienta. |
| **Węzeł wejściowy (guard)** | Pierwszy przekaźnik obwodu; jedyny, który zna adres IP klienta. |
| **Węzeł środkowy (middle)** | Drugi przekaźnik obwodu; nie zna ani nadawcy, ani odbiorcy. |
| **Węzeł wyjściowy (exit)** | Ostatni przekaźnik; nawiązuje połączenie z serwerem docelowym. |
| **Komórka (cell)** | Jednostka danych o stałym rozmiarze przesyłana między przekaźnikami. |
| **Strumień (stream)** | Pojedyncze połączenie TCP aplikacji multipleksowane w obwodzie. |
| **Serwer katalogowy (directory authority)** | Zaufany serwer głosujący nad listą aktywnych przekaźników. |
| **Konsensus (consensus)** | Podpisany dokument opisujący aktualny stan sieci. |
| **Usługa cebulowa (onion service)** | Usługa dostępna wyłącznie wewnątrz sieci Tor pod adresem `.onion`. |
| **Most (bridge)** | Niepubliczny przekaźnik wejściowy służący do omijania cenzury. |

## 1.2. Potrzeba używania protokołu

Standardowa komunikacja w Internecie nie zapewnia anonimowości. Nawet przy użyciu szyfrowania (np. TLS/HTTPS) chroniona jest wyłącznie **treść** komunikacji, natomiast **metadane** pozostają jawne:

- nagłówek IP zawiera adres nadawcy i odbiorcy,
- dostawca Internetu (ISP), operator sieci lokalnej czy państwowy system nadzoru widzi, z jakimi serwerami łączy się użytkownik, kiedy i jak często,
- serwer docelowy poznaje adres IP użytkownika, a tym samym jego przybliżoną lokalizację i tożsamość u dostawcy,
- nazwa serwera często wycieka w zapytaniach DNS oraz w polu SNI uzgadniania TLS.

Analiza ruchu (ang. *traffic analysis*) samych metadanych pozwala ustalić, kto, z kim, kiedy i jak często się komunikuje, co bywa równie wrażliwe jak sama treść rozmowy.

Rozwiązania pośrednie, takie jak pojedynczy serwer proxy czy VPN, przenoszą jedynie zaufanie z dostawcy Internetu na operatora usługi — operator ten widzi jednocześnie, kim jest użytkownik i z czym się łączy, stanowiąc pojedynczy punkt awarii prywatności.

Protokół Tor odpowiada na tę potrzebę, rozdzielając wiedzę o połączeniu pomiędzy kilka niezależnych węzłów, z których żaden nie zna jednocześnie nadawcy i odbiorcy. Typowe zastosowania obejmują:

- **ochronę prywatności** zwykłych użytkowników przed śledzeniem i profilowaniem,
- **omijanie cenzury** w krajach blokujących dostęp do informacji,
- **ochronę dziennikarzy i ich źródeł**, sygnalistów oraz działaczy praw człowieka,
- **bezpieczeństwo operacyjne** instytucji (np. wywiad otwartoźródłowy, testy bezpieczeństwa bez ujawniania adresów organizacji),
- **udostępnianie usług** bez ujawniania lokalizacji serwera (usługi cebulowe), np. anonimowe skrzynki dla sygnalistów.

## 1.3. Ogólny opis protokołu

Tor jest implementacją **trasowania cebulowego** (ang. *onion routing*) drugiej generacji. Działa w warstwie aplikacji ponad TCP i udostępnia aplikacjom lokalny interfejs proxy SOCKS.

### Architektura

W sieci Tor wyróżnia się trzy rodzaje uczestników:

1. **Klienci** — budują obwody i przesyłają nimi ruch.
2. **Przekaźniki** — utrzymywane przez wolontariuszy węzły przekazujące komórki. Każdy przekaźnik posiada długoterminowe klucze tożsamości oraz krótkoterminowe klucze do uzgadniania obwodów.
3. **Serwery katalogowe** — niewielki, stały zbiór zaufanych serwerów, które co godzinę głosują i publikują podpisany **konsensus** zawierający listę przekaźników, ich klucze, przepustowość i flagi (np. `Guard`, `Exit`, `Stable`, `Fast`).

### Zasada działania

1. **Pobranie konsensusu.** Klient pobiera aktualny konsensus i weryfikuje podpisy większości serwerów katalogowych.
2. **Wybór ścieżki.** Klient samodzielnie wybiera trzy przekaźniki: wejściowy (z niewielkiego, długo utrzymywanego zestawu *guardów*), środkowy i wyjściowy (zgodny z polityką wyjścia dla docelowego portu). Wybór jest ważony przepustowością.
3. **Budowa obwodu (telescoping).** Klient zestawia połączenie TLS z węzłem wejściowym i przeprowadza z nim uzgodnienie klucza (*ntor*, oparte na Curve25519). Następnie, przez już zestawiony fragment obwodu, rozszerza go o kolejne węzły komórką `EXTEND2`, uzgadniając z każdym osobny klucz sesyjny. Dzięki temu każdy przekaźnik zna wyłącznie swojego poprzednika i następnika.
4. **Szyfrowanie warstwowe.** Dane wysyłane przez klienta są szyfrowane kolejno kluczami węzła wyjściowego, środkowego i wejściowego (warstwy „cebuli”). Każdy przekaźnik zdejmuje jedną warstwę (AES-128 w trybie CTR) i przekazuje komórkę dalej. W kierunku przeciwnym każdy przekaźnik dodaje warstwę, a klient zdejmuje wszystkie.
5. **Przesyłanie strumieni.** Klient otwiera w obwodzie strumień komórką `RELAY_BEGIN` z adresem docelowym; węzeł wyjściowy nawiązuje połączenie TCP z serwerem i przekazuje dane w komórkach `RELAY_DATA`. Rozwiązywanie nazw DNS również odbywa się po stronie węzła wyjściowego.
6. **Rotacja obwodów.** Obwody są okresowo wymieniane (domyślnie co ok. 10 minut dla nowych strumieni), co ogranicza możliwość łączenia aktywności użytkownika.

```
Klient ──TLS──▶ Guard ──TLS──▶ Middle ──TLS──▶ Exit ──TCP──▶ Serwer
 [E_g(E_m(E_e(dane)))]  [E_m(E_e(dane))]   [E_e(dane)]     dane
 zna: wszystko     zna: klienta,    zna: guard,      zna: middle,
                   middle           exit             serwer
```

### Komórki

Komunikacja między przekaźnikami odbywa się w **komórkach o stałym rozmiarze** (514 bajtów w aktualnych wersjach protokołu łącza: 4-bajtowy identyfikator obwodu, 1-bajtowe polecenie i 509 bajtów danych). Stały rozmiar utrudnia analizę ruchu na podstawie długości pakietów. Wyróżnia się:

- **komórki sterujące** (np. `CREATE2`, `CREATED2`, `DESTROY`, `PADDING`) — interpretowane przez przekaźnik, który je odbiera,
- **komórki przekazywane** (`RELAY`) — przenoszą zaszyfrowane warstwowo polecenia między klientem a węzłem docelowym obwodu (`BEGIN`, `DATA`, `END`, `EXTEND2`, `SENDME` itd.).

Kontrola przepływu realizowana jest na poziomie obwodu i strumienia za pomocą komórek `SENDME`.

### Usługi cebulowe

Protokół umożliwia także anonimowość **strony serwerowej**. Usługa cebulowa (wersja 3) identyfikowana jest adresem `.onion` wyprowadzonym z jej klucza publicznego Ed25519 (56 znaków). Usługa publikuje zaszyfrowany deskryptor w rozproszonej tablicy mieszającej, wskazując **punkty wprowadzenia** (*introduction points*). Klient wybiera **punkt spotkania** (*rendezvous point*), przekazuje go usłudze przez punkt wprowadzenia, po czym obie strony łączą się z punktem spotkania własnymi obwodami. Połączenie jest szyfrowane od końca do końca, a żadna ze stron nie poznaje adresu IP drugiej.

### Odporność na cenzurę

Ponieważ lista publicznych przekaźników jest jawna, może być łatwo blokowana. Dlatego protokół przewiduje **mosty** (niepubliczne węzły wejściowe) oraz **transporty wtykowe** (*pluggable transports*, np. obfs4, Snowflake, meek), które maskują ruch Tor jako losowy szum lub ruch innego protokołu.
