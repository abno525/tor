# 2. Założenia projektowe

Niniejszy dokument stanowi drugą część dokumentacji projektowej protokołu Tor. Opisuje wymagania stawiane protokołowi, przyjęte założenia projektowe (w tym model zagrożeń) oraz ograniczenia wynikające z dokonanych wyborów. Ogólny opis protokołu znajduje się w dokumencie `01-wstep.md`.

## 2.1. Wymagania w stosunku do protokołu

### Wymagania funkcjonalne

| ID | Wymaganie |
|---|---|
| WF-1 | Protokół musi umożliwiać klientowi nawiązanie połączenia TCP z dowolnym serwerem w Internecie za pośrednictwem sieci przekaźników. |
| WF-2 | Klient musi samodzielnie wybierać ścieżkę (obwód) składającą się domyślnie z trzech przekaźników. |
| WF-3 | Protokół musi umożliwiać przesyłanie wielu strumieni TCP w ramach jednego obwodu. |
| WF-4 | Protokół musi udostępniać aplikacjom interfejs proxy SOCKS (wersje 4, 4a i 5), bez konieczności ich modyfikacji. |
| WF-5 | Rozwiązywanie nazw DNS musi odbywać się po stronie węzła wyjściowego, aby nie ujawniać odwiedzanych domen lokalnie. |
| WF-6 | Każdy przekaźnik musi móc zdefiniować politykę wyjścia (*exit policy*) określającą dozwolone adresy i porty docelowe. |
| WF-7 | Protokół musi zapewniać mechanizm rozpowszechniania informacji o przekaźnikach (konsensus podpisany przez serwery katalogowe). |
| WF-8 | Protokół musi umożliwiać udostępnianie usług z ukryciem ich lokalizacji (usługi cebulowe, adresy `.onion`). |
| WF-9 | Protokół musi umożliwiać łączenie się z siecią przez niepubliczne mosty i transporty wtykowe. |
| WF-10 | Protokół musi zapewniać kontrolę przepływu na poziomie obwodu i strumienia. |

### Wymagania niefunkcjonalne

| ID | Kategoria | Wymaganie |
|---|---|---|
| WN-1 | Anonimowość | Żaden pojedynczy przekaźnik nie może jednocześnie znać tożsamości (adresu IP) klienta i adresu serwera docelowego. |
| WN-2 | Poufność | Ruch między klientem a węzłem wyjściowym musi być szyfrowany warstwowo; każde łącze między przekaźnikami musi być chronione TLS. |
| WN-3 | Integralność | Modyfikacja komórek przez przekaźniki pośrednie musi być wykrywalna przez odbiorcę w obwodzie. |
| WN-4 | Utajnienie przekazywania (*forward secrecy*) | Przejęcie długoterminowych kluczy przekaźnika nie może umożliwić odszyfrowania wcześniej zarejestrowanego ruchu. |
| WN-5 | Odporność na analizę ruchu | Komórki muszą mieć stały rozmiar; protokół powinien umożliwiać dodawanie ruchu wypełniającego (*padding*). |
| WN-6 | Użyteczność | Opóźnienia muszą pozwalać na interaktywne korzystanie z sieci (przeglądanie WWW, komunikatory, SSH). |
| WN-7 | Skalowalność | Sieć musi obsługiwać tysiące przekaźników i miliony użytkowników dziennie. |
| WN-8 | Rozwijalność | Protokół musi umożliwiać negocjację wersji i wprowadzanie nowych mechanizmów (np. nowych uzgodnień kluczy) bez przerywania działania sieci. |
| WN-9 | Odporność na cenzurę | Ruch klienta powinien dać się zamaskować tak, aby nie był łatwo identyfikowalny przez systemy DPI. |
| WN-10 | Otwartość | Specyfikacja i implementacja muszą być publicznie dostępne, aby umożliwić niezależny audyt. |

## 2.2. Założenia w stosunku do protokołu

### Model zagrożeń

Protokół zakłada przeciwnika **lokalnego i częściowego**, który może:

- obserwować fragment sieci (np. łącze użytkownika lub łącza części przekaźników),
- uruchamiać lub przejmować część przekaźników,
- modyfikować, opóźniać, usuwać lub wstrzykiwać ruch na kontrolowanych łączach,
- prowadzić aktywne ataki na serwery katalogowe (zakłada się jednak, że nie przejmie większości z nich).

Protokół **nie zakłada** ochrony przed **globalnym pasywnym przeciwnikiem**, czyli podmiotem zdolnym jednocześnie obserwować ruch wchodzący do sieci i wychodzący z niej.

### Założenia architektoniczne

1. **Trasowanie po stronie źródła.** To klient, a nie sieć, wybiera ścieżkę — przekaźniki nie wpływają na wybór kolejnych węzłów.
2. **Trzy przekaźniki w obwodzie.** Długość ścieżki jest kompromisem: jeden węzeł znałby oba końce, dwa umożliwiałyby łatwą korelację, a dłuższe ścieżki zwiększają opóźnienia bez proporcjonalnego wzrostu anonimowości.
3. **Niski czas opóźnienia.** Tor jest siecią o niskich opóźnieniach (*low-latency*) — nie stosuje mieszania ani celowego opóźniania wiadomości (w przeciwieństwie do sieci typu *mixnet*), co umożliwia ruch interaktywny.
4. **Transport TCP.** Protokół przenosi wyłącznie strumienie TCP; połączenia między przekaźnikami również korzystają z TCP i TLS.
5. **Stały zestaw węzłów wejściowych.** Klient długo korzysta z tego samego, niewielkiego zbioru węzłów *guard*, co ogranicza prawdopodobieństwo, że z czasem trafi na węzeł kontrolowany przez przeciwnika.
6. **Jeden przekaźnik na operatora w obwodzie.** Klient nie wybiera do jednego obwodu dwóch przekaźników z tej samej rodziny (deklarowanej przez operatora) ani z tej samej podsieci /16.
7. **Ważenie przepustowością.** Prawdopodobieństwo wyboru przekaźnika jest proporcjonalne do jego zmierzonej przepustowości, co równoważy obciążenie sieci.
8. **Częściowo scentralizowany katalog.** Informacja o sieci pochodzi od niewielkiej, stałej grupy serwerów katalogowych, których klucze są wbudowane w oprogramowanie klienta. Konsensus jest ważny, jeśli podpisała go większość z nich.
9. **Wolontariat.** Przekaźniki prowadzone są przez niezależnych wolontariuszy; zakłada się, że znaczna część z nich jest uczciwa i niezwiązana ze sobą.

### Założenia kryptograficzne

| Zastosowanie | Mechanizm |
|---|---|
| Szyfrowanie łączy między przekaźnikami | TLS (1.2/1.3) |
| Uzgadnianie kluczy obwodu | ntor (Curve25519 + HMAC-SHA256) |
| Szyfrowanie warstw komórek | AES-128-CTR |
| Integralność komórek przekazywanych | skrót bieżący SHA-1 (*running digest*) |
| Tożsamość przekaźników | Ed25519 (oraz historycznie RSA-1024) |
| Tożsamość usług cebulowych (v3) | Ed25519 |
| Podpisy konsensusu | RSA (klucze serwerów katalogowych) |

Zakłada się, że wymienione prymitywy kryptograficzne są bezpieczne, a przeciwnik nie dysponuje możliwością ich złamania w rozsądnym czasie.

### Założenia dotyczące użytkownika

- Użytkownik korzysta z aplikacji, która nie ujawnia jego tożsamości w warstwie aplikacji (np. **Tor Browser** zamiast zwykłej przeglądarki).
- Użytkownik stosuje szyfrowanie od końca do końca (np. HTTPS) w celu ochrony treści przed węzłem wyjściowym.
- Użytkownik nie loguje się w tej samej sesji do kont powiązanych z jego prawdziwą tożsamością, jeśli zależy mu na anonimowości.

## 2.3. Ograniczenia protokołu

### Ograniczenia bezpieczeństwa

1. **Korelacja końców (end-to-end correlation).** Przeciwnik obserwujący jednocześnie ruch wchodzący do węzła wejściowego i wychodzący z węzła wyjściowego może powiązać oba strumienie na podstawie wzorców czasowych i objętości, niezależnie od szyfrowania. Jest to bezpośrednia konsekwencja założenia o niskich opóźnieniach.
2. **Brak ochrony przed globalnym przeciwnikiem.** Zgodnie z modelem zagrożeń protokół nie chroni przed podmiotem monitorującym dużą część Internetu.
3. **Widoczność ruchu na węźle wyjściowym.** Węzeł wyjściowy widzi niezaszyfrowaną treść, jeśli aplikacja nie stosuje własnego szyfrowania (np. HTTP zamiast HTTPS), i może ją podsłuchiwać lub modyfikować.
4. **Ataki Sybil.** Przeciwnik może uruchomić wiele przekaźników, aby zwiększyć szansę znalezienia się na obu końcach obwodu. Środki zaradcze (rodziny, podsieci, monitoring serwerów katalogowych) ograniczają, ale nie eliminują tego ryzyka.
5. **Odcisk palca strony (website fingerprinting).** Lokalny obserwator łącza klienta może w pewnym stopniu rozpoznać odwiedzaną stronę na podstawie wzorca ruchu, mimo stałego rozmiaru komórek.
6. **Brak anonimizacji warstwy aplikacji.** Protokół ukrywa adres IP, ale nie chroni przed ujawnieniem tożsamości przez samą aplikację (pliki cookie, wtyczki, fingerprinting przeglądarki, metadane dokumentów).
7. **Zaufanie do serwerów katalogowych.** Przejęcie większości serwerów katalogowych pozwoliłoby przeciwnikowi kontrolować obraz sieci widziany przez klientów.
8. **Rozpoznawalność ruchu.** Fakt korzystania z sieci Tor jest widoczny dla obserwatora łącza, jeśli nie są używane mosty z transportami wtykowymi.

### Ograniczenia funkcjonalne

1. **Tylko TCP.** Protokół nie przenosi ruchu UDP ani ICMP, co wyklucza bezpośrednie wsparcie m.in. dla VoIP, gier sieciowych czy protokołu QUIC.
2. **Obsługa DNS.** Węzły wyjściowe rozwiązują wyłącznie podstawowe zapytania (adresy A/AAAA i zapytania odwrotne); inne typy rekordów nie są obsługiwane.
3. **Polityki wyjścia.** Wiele węzłów wyjściowych blokuje określone porty (np. 25/SMTP), co uniemożliwia korzystanie z niektórych usług.
4. **Blokady po stronie serwerów.** Lista węzłów wyjściowych jest publiczna, dlatego część serwisów blokuje ruch z sieci Tor lub wymaga dodatkowej weryfikacji (CAPTCHA).

### Ograniczenia wydajnościowe

1. **Opóźnienia.** Przejście przez trzy przekaźniki rozmieszczone na świecie oraz warstwowe szyfrowanie zwiększają czas odpowiedzi w porównaniu z połączeniem bezpośrednim; połączenia z usługami cebulowymi (sześć przekaźników) są jeszcze wolniejsze.
2. **Przepustowość.** Przepustowość obwodu jest ograniczona najwolniejszym przekaźnikiem na ścieżce oraz całkowitą przepustowością udostępnianą przez wolontariuszy.
3. **Narzut komórek.** Stały rozmiar komórek powoduje narzut przy przesyłaniu małych porcji danych.
4. **Head-of-line blocking.** Multipleksowanie wielu obwodów w jednym połączeniu TLS/TCP między przekaźnikami powoduje, że utrata pakietu wstrzymuje ruch wszystkich obwodów na tym łączu.
5. **Podatność na przeciążenia i ataki DoS.** Ograniczone zasoby przekaźników i serwerów katalogowych czynią sieć podatną na ataki odmowy usługi, szczególnie wobec usług cebulowych.

### Ograniczenia organizacyjne i prawne

- Sieć zależy od wolontariuszy utrzymujących przekaźniki; liczba węzłów wyjściowych jest ograniczona ze względu na ryzyko prawne ich operatorów.
- W niektórych państwach korzystanie z Tora lub uruchamianie przekaźników jest ograniczane bądź zakazane.
