# Zmiany

## 1.6.6

- Zapis klipu bez 5-sekundowych przestojów: ścieżka „Wszystko razem” miksuje się w trakcie nagrywania, zapis tylko składa plik.
- Szybszy zapis klipu w czasie gry: ffmpeg zapisu ma wyższy priorytet i Windows go nie dławi.
- Gra na pełnym ekranie: dymek bez kadru, od razu.
- Dźwięk zapisu gra od razu, nie czeka na kadr.
- Lista klipów odświeża się dopiero, gdy okno widać.
- Szybszy start: bez sprawdzania enkoderów NVIDIA i Intel, gdy takiej karty nie ma.
- Dziennik: statystyki i mikrofon co 10 min (od razu, gdy coś jest nie tak).
- Dziennik: wpis przy zamknięciu z menu.

## 1.6.5

- Nowy dymek: u góry na środku, jeden rząd, kadr z klipu i długość.
- Czas do zniknięcia to zielone tło, które się kurczy.
- Błąd = czerwony, ostrzeżenie = żółty.
- Dymki w oknie mają ten sam kształt.
- Biblioteka: tło z napisów widać mocniej.
- Zmiana nazwy klipu: prawy przycisk → Zmień nazwę.
- Edytor: Ctrl+Z cofa, Ctrl+Y ponawia.
- Instalator ma zawsze ten sam FFmpeg (rzadziej blokowany przez antywirusy).
- Lżejszy kod: usunięta wersja na Maca (zostaje 1.6.0).
- ShareX i ok. 150 innych programów (narzędzia, launchery, komunikatory) nie są już brane za grę.

## 1.6.4

- Czarny obraz: restart działa też, gdy po czarnym ekranie rusza się kursor.
- Wyłączanie Windows nie zapisuje już błędów dźwięku.

## 1.6.3

- Brak RAM nie wywala już Clipeona. Pokazuje „Out of RAM” i wraca sam.
- Dziennik pokazuje zużycie RAM.

## 1.6.2

- **Lista wyboru gry nie chowa się już pod kartami.** Rozwijana lista przy przycisku gry (Automatycznie / gry) była przykryta przez karty Ustawień i prześwitywała — teraz leży nad wszystkim i rozmywa to, co pod nią.
- **Zapis klipu bez 5-sekundowych przestojów.** Co kilka zapisów klip zapisywał się ok. 5,4 s zamiast pół sekundy. Ścieżka „Wszystko razem” nie idzie już przez lokalne połączenie sieciowe, tylko przez plik, i ma limit 1,2 s (gdyby miks się zawiesił, Clipeon miksuje przy składaniu pliku). Każdy kawałek miksu dekoduje tylko swój fragment dźwięku, więc miks jest ok. 2× szybszy — wynik bajt w bajt taki sam jak wcześniej. Dziennik pokazuje teraz czasy poszczególnych etapów zapisu i prawdziwy czas do pojawienia się dymka (wcześniej doliczał czas, przez który dymek był widoczny).
- **WebP / GIF zostaje po „Cofnij wszystko”.** Po zapisie WebP i kliknięciu „Cofnij wszystko”, żeby wybrać inną długość, format po cichu wracał do MP4 — kolejny zapis wychodził jako MP4 (i podmieniał oryginał). Teraz „Cofnij wszystko” cofa zmiany klipu, ale wybrany format zostaje (przy dłuższym klipie zaznacza od razu 15 s). Dopiero kolejne kliknięcie, gdy nie ma już nic innego do cofnięcia, wraca do MP4.
- Przycisk „Zapisz” w oknie nie zamraża okna, gdy Clipeon akurat jest zajęty.
- **Klip zapisuje się przy każdej nazwie gry.** Gdy opis pliku .exe gry miał w środku niewidoczne znaki (bajty NUL), nazwa wyglądała jak „game4□□l”, a zapis klipu kończył się błędem „nul byte found in provided data”. Clipeon czyści teraz nazwy gier i programów z takich znaków wszędzie: w liście gier, w ustawieniach, w dzienniku, w metadanych klipu i w nazwie pliku ikony. Zapamiętana zepsuta nazwa z ustawień naprawia się sama przy starcie.

## 1.6.1

- **Szukanie w bibliotece.** Nad klipami jest jeden pasek: „Szukaj gry…”, data i „Ulubione”. Kliknięcie w pole rozwija listę gier, a pisanie ją zawęża (i od razu zawęża klipy). Wybrana gra staje się białą plakietką w polu; ✕ albo Backspace ją zdejmuje. Ctrl+F przenosi do szukania.
- **Data:** Kiedykolwiek, Dzisiaj, Ostatnie 7 dni, Ostatnie 30 dni albo dowolny dzień z kalendarza (kropka = tego dnia są klipy).
- **Ulubione:** gwiazdka na kafelku (po najechaniu), w edytorze i w menu pod prawym przyciskiem. Przycisk „Ulubione” pokazuje tylko klipy z gwiazdką, a automatyczne sprzątanie nigdy ich nie usuwa.
- Wszystkie filtry działają naraz (gra + data + ulubione), osobno w Klipach i w Filmach. „Zaznacz wszystko” i poprzedni / następny klip w edytorze biorą tylko to, co widać. Gdy nic nie pasuje — „Wyczyść filtry”.
- Przy wielu grach pod paskiem jest tylko 5 ostatnio granych i „+ N gier” (otwiera listę wszystkich).
- **Spokojniejszy wygląd biblioteki:** mniejszy tytuł z liczbą klipów obok, pasek szukania przyklejony u góry przy przewijaniu, gry jako zwykły tekst, sekcje dat z liczbą klipów, nazwa gry pod kadrem, długość w dolnym rogu, przygaszone tło. Po przytrzymaniu myszki na kafelku klip odtwarza się bez dźwięku, a cienka kreska pokazuje postęp.
- **Szybszy dymek „Klip zapisany”** (z ok. 2–4 s do ok. 1 s od skrótu): ścieżka „Wszystko razem” koduje się kawałkami naraz, plik zapisuje się za jednym razem (bez drugiego przepisywania całego pliku), a kadr do dymka bierze się z pamięci, bez czytania pliku. Dźwięk i dymek przychodzą razem i dopiero po poprawnym zapisie. Gdyby szybki zapis się nie udał, Clipeon zapisuje klip po staremu.
- **Ustawienia bez gubienia bufora:** folder, dźwięk i dymek po zapisie, skróty, sprzątanie, wygląd, język, komenda głosowa i długość bufora zmieniają się bez zaczynania nagrywania od nowa. Zmiana jakości, ekranu albo dźwięku dalej zaczyna nagrywanie od nowa — Clipeon najpierw pyta i proponuje „Zapisz klip i zmień”.
- **Dla nerdów → Zaawansowane → „Podpis Clipeona w pliku”** (domyślnie włączony). Wyłączony: klipy, filmy i zapisy z edytora nie mają w metadanych „Clipped with Clipeon”.
- Od tej wersji Clipeon wychodzi tylko na Windows. Wersja na Maca zostaje na 1.6.0.

## 1.6.0

- **Clipeon na Maca** (macOS 13 Ventura i nowszy, procesory Apple i Intel). Nagrywa w tle tak jak na Windows i ma to samo okno: bibliotekę klipów, edytor, filmy i ustawienia.
  - Obraz: ScreenCaptureKit (bez żółtej ramki), kodowanie sprzętowe Maca (VideoToolbox, H.264 albo HEVC). Ekrany Retina nagrywają się w najwyżej 1440 px wysokości.
  - Dźwięk: komputer (bez samego Clipeona), osobno gra i „Discord i reszta”, mikrofon. Komenda głosowa działa tak samo.
  - Skróty ⌥F10 (klip), ⌥F9 (film) i ⌥F8 (znacznik) działają nad grą. Na laptopach klawisze F wciska się z klawiszem fn.
  - Dymek „Klip zapisany” z kadrem w prawym górnym rogu, także nad grą na pełnym ekranie. Rozpoznawanie gry na wierzchu, jej nazwa i ikona w bibliotece, „Nagrywaj tylko grę”.
  - Przy pierwszym starcie macOS pyta o zgodę na nagrywanie ekranu (i mikrofonu, gdy jest włączony). Wersja na Maca nie ma podpisu Apple, więc po każdej aktualizacji macOS może zapytać o zgodę jeszcze raz.
  - Plik `.dmg` jest w każdym wydaniu obok instalatora dla Windows (z FFmpeg na licencji LGPL w środku), a aktualizacje przychodzą same, jak na Windows.
- **Edytor (Windows i Mac):** przycisk odtwarzania stoi teraz na środku paska pod obrazem, prędkość i narzędzia po prawej, a czas jest przy osi: aktualny po lewej stronie, długość klipu po prawej (jak w Spotify). W podglądzie na pełnym ekranie przycisk pełnego ekranu jest na samym końcu po prawej, za osią czasu.
- **Wyciszanie kawałka dźwięku od nowa:** kliknij w wykres ścieżki (np. Mikrofon) w miejscu, gdzie ma się zacząć cisza — pojawi się żółta kreska — i kliknij drugi raz tam, gdzie ma się skończyć. Albo po prostu przeciągnij w bok od lewej do prawej. Wyciszenie powstaje od razu, bez okienka, jako żółte pole z napisem „Cisza” (nad białą linią głośności); wyciszeń może być kilka, a zachodzące na siebie łączą się w jedno. Przypadkową kreskę albo wyciszenie usuwa prawy przycisk → „Usuń” (kreskę także Esc). Kliknięcie w żółte pole dalej pozwala zostawić np. 30% zamiast ciszy.
- **Klipy pojawiają się od razu po uruchomieniu Clipeona.** Lista nie czeka już, aż Clipeon sprawdzi karty graficzne i uruchomi nagrywanie (to trwało 2–4 s), a okno nie zamarza w tym czasie.
- Na Windows poza edytorem bez zmian w działaniu: kod Clipeona jest tylko podzielony na część wspólną oraz części dla Windows i macOS (`src/macos/`).

## 1.5.9

- Prawy przycisk na rozmyciu (na obrazie albo na jego pasku pod osią) otwiera menu z „Usuń”.
- **Po zapisie wynik pokazuje się w miejscu obrazu**, a nie w panelu: mniejszy kadr z zapisanego pliku (z kadrowaniem i rozmyciami) w kropkowanej ramce, nad nim „✓ Zapisano”, nazwa pliku i rozmiar, pod nim Otwórz / Kopiuj / Pokaż w folderze. Kadr (z uchwytem ⠿ po lewej) można przeciągnąć prosto do Discorda, Eksploratora albo przeglądarki. „Wróć do edycji” w rogu, odtwarzanie albo zmiana w panelu, na osi czy ścieżkach wraca do edycji.
- Przy przeciąganiu klipu do innego programu pod kursorem jest mały, szary, półprzezroczysty podgląd klipu (wcześniej kolorowy).
- Okienko usuwania klipów pyta krótko: „Przenieść do Kosza: 1 klip?”.

## 1.5.8

- **Nowy układ edytora „Studio”.** Po lewej obraz, sterowanie, oś czasu i ścieżki dźwięku, po prawej stały panel: Fragment (Początek `I`, Koniec `O`, Cały), ściszone fragmenty, rozmycia, Format, Rozmiar, Kadr i przełączniki, a na dole „Zapisz”, który widać zawsze. Nic nie chowa się już w rozwijanych menu.
- Na górze: „‹ Klipy”, nazwa i opis klipu, „Cofnij wszystko”, Kopiuj / Pokaż w folderze / Usuń oraz przejście do poprzedniego i następnego klipu („3 / 27”, z filtrem gry, jeśli jest wybrany).
- Podgląd ma prędkości 0,5× / 1× / 2×, a nad uchwytami osi widać czas początku i końca. Pod osią jest podziałka sekund.
- **Ściszanie fragmentu ścieżki.** Przeciągnij w bok po wykresie ścieżki (Gra, Discord, Mikrofon), żeby zaznaczyć fragment — pojawi się okienko z suwakiem 0–100% (0% = cisza), „Zastosuj” (Enter) i „Na wszystkich ścieżkach”. Ściszony fragment to żółte pole w paski z napisem „30% · 5 s”; jego brzegi da się przeciągać, kliknięcie otwiera okienko jeszcze raz, ✕ usuwa. Słychać to od razu w podglądzie, a zapisany plik ścisza tylko tę ścieżkę (z łagodnym, 20 ms przejściem, bez trzasków). Przeciągnięcie w górę i w dół dalej zmienia głośność całej ścieżki.
- **Rozmycie fragmentu obrazu.** Przycisk z kropelką (albo `B`) i przeciągnięcie po obrazie rysuje prostokąt, który zostanie mocno i gładko rozmyty — tylko w środku ramki, obraz obok zostaje ostry (w zapisanym pliku tak samo jak w podglądzie). Prostokąt da się przesuwać i zmieniać za rogi, może ich być kilka. Ramka znika po kliknięciu obok, `Delete` usuwa wybrane rozmycie. Każde rozmycie ma biały pasek pod osią czasu — domyślnie cały klip, a przeciągając jego brzegi wybierasz, w których sekundach ma być.
- Edytor pamięta ściszenia i rozmycia tak samo jak resztę zmian klipu. Dymek „Przywrócono zmiany z ostatniej edycji tego klipu” zniknął — zmiany po prostu są.
- **Kliknięcie w dymek „Klip zapisany” otwiera ten klip w Clipeonie**, od razu w edytorze (także gdy okno było zamknięte; film otwiera się w zakładce Filmy). Dopóki kursor jest nad dymkiem, dymek nie znika.
- **Przypomnienie o aktualizacji raz dziennie.** Gdy jest nowa wersja, w prawym górnym rogu ekranu, na wierzchu, pojawia się dymek „Nowa wersja Clipeona: X” z przyciskami „Aktualizuj” (instaluje od razu, Clipeon uruchomi się sam) i ✕ (do jutra spokój). Kliknięcie w resztę dymku otwiera Clipeona. Clipeon sprawdza aktualizacje co 6 godzin (wcześniej raz na dobę i dymek tylko raz na uruchomienie).

## 1.5.7

- **Ikony gier także przy starszych klipach.** Clipeon 1.5.6 zapisywał ikonę gry dopiero przy nagrywaniu, więc klipy nagrane wcześniej miały przy nazwie gry tylko literę. Teraz biblioteka sama szuka brakującej ikony: w działających programach oraz w skrótach w menu Start i na pulpicie (także w skrótach gier ze Steama). Znaleziona ikona zostaje zapisana, więc szukanie odbywa się tylko raz. Litera zostaje tylko wtedy, gdy na komputerze nie ma ani gry, ani jej skrótu.

## 1.5.6

- **Nowe kafelki klipów w bibliotece.** Kadr z klipu wypełnia cały kafelek, a na jego dole jest nazwa gry z jej ikoną (wziętą z pliku .exe gry), pod nią data i rozmiar. Długość klipu jest w prawym górnym rogu.
- **Klip nagrany w trybie pulpitu ma nazwę programu**, który był wtedy na wierzchu, np. „Pulpit · Google Chrome”. Wcześniej klipy z przeglądarki, Discorda czy pulpitu nie miały żadnej nazwy.
- **Filtry gier nad listą**: Wszystkie, każda gra osobno, Pulpit (z liczbą klipów). „Zaznacz wszystko” i Shift+klik biorą tylko klipy z wybranej gry, a podsumowanie pod tytułem liczy to, co widać.
- Nazwa gry była zapisywana w klipie od dawna, ale biblioteka jej nie pokazywała (błąd w przekazywaniu miniatury) — teraz widać ją też w tytule edytora.
- W pliku zostaje znak, że klip nagrał Clipeon: komentarz „Clipped with Clipeon 1.5.6” (we właściwościach pliku, pole „Komentarze”), obok nazwy gry w tytule. Przycięte i zmniejszone wersje dziedziczą go z oryginału. Nazwy plików zostają takie jak były (`Clipeon_…`).
- **Nowy układ edytora: „Zapisz” widać zawsze.** Na dole okienka jest pasek przyklejony do krawędzi: Format, Rozmiar, Kadr i Opcje (Dokładne cięcie, Zachowaj oryginał) rozwijają się z niego w górę, a obok są „Cofnij zmiany” i „Zapisz”. Wcześniej przy wielu rozmiarach okna format, rozmiar i przycisk zapisu były pod dołem okienka i trzeba było je przewijać. Obraz zajmuje teraz całą resztę wysokości okienka.
- „Początek tutaj”, „Koniec tutaj” i „Cały klip” stoją obok czasu, a oś czasu ma własny rząd, wyrównany z wykresami ścieżek dźwięku.
- **Cofnij zmiany**: jednym kliknięciem wraca cały klip, głośność 100%, bez kadru, MP4 bez zmiany rozmiaru.
- Kadr da się zacząć z menu „Kadr”: wybór proporcji (Dowolny, 16:9, 9:16, 1:1) od razu pokazuje ramkę.
- **Znaczek „Niezapisane zmiany” na kafelkach w bibliotece**: od razu widać, które klipy mają zapamiętane zmiany z edytora (z długością zaznaczenia, np. „· 9 s”).
- **Edytor pamięta zmiany każdego klipu.** Gdy przytniesz klip, zmienisz głośność ścieżek (Gra, Discord i reszta, Mikrofon), wykadrujesz go, wybierzesz GIF / WebP, rozmiar albo „Zachowaj oryginał” i wyjdziesz z edytora bez zapisywania, to przy następnym otwarciu tego samego klipu wszystko wraca tak, jak było — a odtwarzanie zaczyna się od zaznaczonego fragmentu. Dymek mówi wtedy „Przywrócono zmiany z ostatniej edycji tego klipu”.
- Każdy klip ma swoje zmiany; inne klipy otwierają się jak zawsze, bez zmian. Zmiany przetrwają też zamknięcie Clipeona.
- Po „Zapisz” z zastąpieniem oryginału zmiany są już w pliku, więc klip otwiera się potem od zera. Usunięty klip jest zapominany, a gdy pod tą samą nazwą pojawi się inny plik, stare zmiany do niego nie wracają.
- Przełącznik „Zachowaj oryginał” od razu zmienia napis pod przyciskiem zapisu (wcześniej „Nowa wersja zastąpi oryginał” zostawało do następnej zmiany).

## 1.5.5

- **Clipeon wykrywa czarny obraz w nagraniu.** Po starcie komputera Windows potrafił oddawać Clipeonowi same czarne klatki — enkoder pracował normalnie, więc Clipeon nic nie zgłaszał, a wszystkie klipy przez kilka godzin wychodziły czarne. Teraz Clipeon dwa razy na sekundę sprawdza, czy nagrywany obraz nie jest całkiem czarny. W grach czarny ekran bywa prawdziwy, więc po 10 s czerni Clipeon tylko ostrzega (dymek z dźwiękiem i żółty pasek „Nagranie jest czarne” w oknie). Po 20 s uruchamia przechwytywanie od nowa, a gdy dalej jest czarno, po kolejnych 10 s przechodzi na drugą metodę nagrywania (Desktop Duplication zamiast Windows Graphics Capture albo odwrotnie). Gdy obraz wróci, ostrzeżenie znika samo.
- Czarny ekran ładowania gry z kursorem albo kręciołkiem nie liczy się jako czerń — liczy się tylko obraz, na którym nie ma ani jednego jaśniejszego piksela.
- Dla nerdów: wpis „Statystyki (60 s)” w dzienniku mówi, od ilu sekund obraz jest całkiem czarny.
- **Usuwanie klipu pyta, zanim przeniesie go do Kosza.** Okienko „Przenieść klip do Kosza?” w ogóle się nie pokazywało (brak uprawnienia w oknie), a klip i tak szedł do Kosza — także zaznaczone klipy. Teraz pytanie się pojawia, a „Anuluj” naprawdę anuluje.
- Aplikacja Claude, ChatGPT, Obsidian, CrosshairX i panel Sound Blastera nie są już brane za grę (dźwięk „Gra” nagrywał np. `claude.exe` zamiast gry).
- Clipeon nie kasuje już Twoich pustych podfolderów w folderze klipów — przy każdym starcie znikał każdy pusty folder, a miały znikać tylko puste foldery miesięcy (np. `2026-11`).
- Tuż po starcie komputera nagrywanie nie restartuje się już w kółko: enkoder ma 10 s na pierwszą klatkę (było 4 s), a strażnik nie pisze „nagrywanie znów działa”, zanim naprawdę przyjdzie obraz.
- Porządki: usunięte nieużywane style okna.

## 1.5.4

- **Okienko edytora klipu nie skacze już w bok.** Przy niektórych rozmiarach okna (np. po wybraniu WebP lub GIF, gdy znikają ścieżki dźwięku) pasek przewijania z prawej pojawiał się i znikał w kółko, a całe okienko z filmem drgało o kilka pikseli. Teraz miejsce na pasek jest zarezerwowane na stałe, więc nic się nie przesuwa. Pasek przewijania w edytorze jest też cienki i ciemny jak w reszcie programu.
- W Ustawieniach (dla nerdów) tekst „Zajmuje to ok. … pamięci RAM” pod suwakiem „Ile ostatnich sekund” nie przeskakuje już do drugiej linii przy przesuwaniu suwaka, więc reszta ustawień pod nim nie podskakuje.
- Opis wydania na GitHubie nie ma już zdania „Masz już Clipeona 1.2.0 lub nowszego?”.

## 1.5.3

- **Zapis klipu głosem nie zapisuje już klipów, gdy nic nie mówisz.** W 1.5.2 ciche szumy z mikrofonu i klikanie klawiatury potrafiły wyjść „podobne do frazy” i w kilka minut robiło się kilkadziesiąt klipów. Teraz Clipeon bierze pod uwagę tylko dźwięk prawie tak głośny jak Twoja fraza przy nauce i z dłuższym, ciągłym dźwiękiem (samogłoską), a nie krótkie trzaski. Próg dopasowania jest też ostrzejszy.
- Zapis klipu głosem jest teraz jasno opisany jako troll opcja (znaczek „eksperyment”): w zwykłym widoku Ustawień pod nazwą stoi „Bardzo wadliwe — to bardziej żart niż prawdziwa funkcja”, a dla nerdów pełne ostrzeżenie, że jest dla beki i nie działa poprawnie.
- Frazę nauczoną w 1.5.2 trzeba nauczyć jeszcze raz (Ustawienia → Skróty → „Naucz frazy”) — stara nie pamięta, jak głośno mówisz.

## 1.5.2

- **Klip zapisany głosem** (troll funkcja — pewnie nie zawsze zadziała, ale jest dla beki). Ustawienia → Skróty → **Zapisz klip głosem**: mówisz swoją frazę, np. „record video”, i Clipeon zapisuje klip jak po Alt+F10. Przy włączaniu klikasz „Naucz frazy” i mówisz ją 3 razy — Clipeon uczy się Twojego głosu, więc akcent nie ma znaczenia, a fraza może być dowolna (też po polsku).
- Wszystko dzieje się na Twoim komputerze: bez internetu, bez konta, bez pobierania modelu mowy (instalator nie rośnie). Rozpoznawanie słucha mikrofonu, który i tak się nagrywa, i zajmuje ok. 0,1% jednego rdzenia procesora.
- Domyślnie wyłączone. Działa, gdy nagrywa się „Mój mikrofon”. Dla nerdów: czułość (mniej pomyłek / zwykła / łatwiej rozpoznaje), a w dzienniku zdarzeń każde rozpoznanie i „prawie” z wynikiem — do dobrania czułości.

## 1.5.1

- **Zmiana języka na angielski działa.** Przełączanie zostało napisane od nowa: słownik jest częścią okna (nic nie jest doczytywane w trakcie), język zmienia się od razu po zapisaniu ustawień, w obie strony i bez przeładowania okna. Teksty, które pojawiają się później (komunikaty, status, lista klipów z datami), też są w wybranym języku.
- Komunikaty o błędach (np. „Nie nagrywa: …”) też są po angielsku — w oknie, w menu przy zegarze i w dymkach.
- Błędy w oknie Clipeona trafiają teraz do dziennika zdarzeń (`clipeon.log`), więc da się zobaczyć, co poszło nie tak.
- Zmiana języka jest sprawdzana testem na prawdziwym Windows: zbudowany Clipeon, prawdziwe okno i config, przełączanie w obie strony i ponowne uruchomienie.
- Strona projektu na GitHubie (README) jest teraz po angielsku, a krótsza wersja po polsku jest na dole.
- **Gdy Windows blokuje ffmpeg, Clipeon mówi to po ludzku.** Smart App Control (albo zasady firmy/szkoły) potrafi nie pozwolić uruchomić niepodpisanego ffmpeg — wtedy klip się nie zapisywał, a dymek pokazywał tylko „Zasady kontroli aplikacji zablokowały ten plik (os error 4551)”. Teraz dymek mówi, co się stało, a kliknięcie otwiera instrukcję: [Windows blokuje ffmpeg](docs/windows-blokuje-ffmpeg.md). To samo przy antywirusie.
- Zablokowana próba enkodera nie nadpisuje już zapamiętanych wyników prób i nie jest powtarzana — blokada nic nie mówi o karcie graficznej.

## 1.5.0

Angielski interfejs, „Nagrywaj tylko grę”, czystsze ustawienia, znikający mikrofon wykrywany i naprawiany, napis „Clipeon” z cząsteczek i wsparcie przez Ko-fi. (Wersje 1.4.10–1.4.12 nie były wydawane osobno — wszystko jest tutaj.)

### Czystsze ustawienia i pasek górny

- **Pasek górny zawsze w jednym rzędzie.** Przy zwężaniu okna nic na siebie nie wchodzi: najpierw chowają się napisy (zostają ikony z podpowiedzią), a w bardzo wąskim oknie wybór gry i pauza.
- **Osobna sekcja „Skróty”** z krótkimi nazwami: Zapisz klip, Nagraj film, Znacznik w filmie.
- Ustawienia zawsze w dwóch równych kolumnach. Karty jakości nie ucinają przycisków: w węższym oknie Filmy schodzą pod Grę i Pulpit, a w bardzo wąskim karty są jedna pod drugą.
- W prostym widoku „Który mikrofon” widać tylko przy włączonym mikrofonie, a „Gra osobno od Discorda” tylko przy włączonym dźwięku z gry. „Dla nerdów” pokazuje wszystko jak dawniej.
- Przycisk Ko-fi na dole Ustawień jest większy.

### Angielski interfejs

- Ustawienia → System → **Język**: Polski albo English. Po angielsku jest okno, dymki i menu przy zegarze.
- Przy pierwszym uruchomieniu Clipeon sam ustawia język jak w Windows (polski Windows → polski, każdy inny → angielski), potem zostaje ten wybrany w Ustawieniach.

### Nagrywaj tylko grę

- Nowy przełącznik w Ustawieniach → Nagrywanie. Gdy przełączysz się z gry (Alt+Tab do Discorda, przeglądarki, na pulpit albo do okna Clipeona), obraz w nagraniu zatrzymuje się na ostatniej, przyciemnionej klatce gry, a po powrocie do gry nagrywa się dalej. Okno na drugim monitorze nie zatrzymuje obrazu. Dźwięk nagrywa się cały czas.
- Gdy w ustawieniach wybrano konkretną grę, liczy się tylko ona. W trybie „Pulpit” przełącznik nie działa (tam nagrywa się wszystko).
- Przy włączonym przełączniku Clipeon nagrywa obraz przez pamięć RAM (na tej drodze da się zatrzymać obraz).

### Poprawki

- **Ścieżka „Gra” nie łapie już Discorda.** Bez wybranej gry ścieżka „Gra” brała dźwięk dowolnego programu na wierzchu, np. Discorda, Spotify albo Steama. Teraz pomija komunikatory, przeglądarki, odtwarzacze, launchery i narzędzia (OBS, Medal, sterowniki kart, terminal itp.).
- **Właściwe kolory na kartach AMD.** Enkoder AMD (H.264) przy obrazie przez pamięć RAM zapisywał pełny zakres kolorów, choć plik mówił, że ograniczony — czernie i biele wychodziły przepalone albo wyblakłe. Teraz dostaje obraz już przeliczony do ograniczonego zakresu.
- **Dźwięk nie rozjeżdża się po zmianie formatu urządzenia.** Gdy słuchawki albo karta dźwiękowa przełączyły się między 44,1 a 48 kHz (np. po podłączeniu innych słuchawek), dźwięk w klipie mógł się przesunąć względem obrazu. Teraz Clipeon prosi Windows o stały format 48 kHz, więc zmiana urządzenia go nie rusza.

### Wsparcie przez Ko-fi

- Na dole Ustawień, pod „Clipeon · by Atsuieon”, jest mała pigułka „Keep Clipeon free · Ko-fi”. Otwiera stronę Ko-fi w zwykłej przeglądarce; w oknie Clipeona nic z Ko-fi się nie ładuje (żadnych zewnętrznych skryptów ani połączeń).
- Na GitHubie: przycisk Ko-fi w README i przycisk „Sponsor” w repozytorium (`.github/FUNDING.yml`).

### Mikrofon, który „znika” z nagrań

Clipeon sam to wykrywa, naprawia i mówi, co jest nie tak.

- **Zamarznięty mikrofon otwiera się od nowa.** Niektóre sterowniki (zwłaszcza USB i Bluetooth, też po uśpieniu komputera) potrafią przestać przysyłać dźwięk bez żadnego błędu. Clipeon brał to za ciszę i do końca nagrywał w ścieżce „Mikrofon” same zera. Teraz, gdy mikrofon przez 2 s nic nie przyśle, Clipeon otwiera go od nowa (żółta kropka „Przełączam…”), a oś czasu dźwięku dalej zgadza się z obrazem.
- **Żółty mikrofon przy statusie**, gdy mikrofon nagrywa, ale chyba nie głos. Najedź na niego, żeby zobaczyć powód:
  - mikrofon jest wyciszony w Windows albo ma głośność 0 (część słuchawek wycisza go tak przyciskiem),
  - Windows nie pozwala programom używać mikrofonu (Prywatność i zabezpieczenia → Mikrofon), z instrukcją, co włączyć,
  - mikrofon dalej nic nie przysyła mimo kilku prób,
  - wybrany mikrofon jest odłączony i Clipeon nagrywa z innego (z jego nazwą),
  - od 2 minut idealna cisza cyfrowa (np. wyciszenie przyciskiem, którego Windows nie widzi; mikrofony z bramką szumów, np. NVIDIA Broadcast, też tak mają, gdy nikt nie mówi).
  Uwaga znika sama, gdy mikrofon znowu nagrywa.
- **Dymek „Problem z mikrofonem” i nowy dźwięk ostrzeżenia** (dwa krótkie „dzyń”, inne niż dźwięk zapisu i błędu) przy każdym z tych problemów. Ten sam problem najwyżej raz na pół godziny, żeby nie przeszkadzać w grze. Dźwięk wyłącza ten sam przełącznik co dźwięk po zapisaniu.
- **Dziennik**: nazwa mikrofonu, z którego Clipeon nagrywa, i co minutę jego głośność (szczyt w dB, liczba pakietów, ile z nich to same zera). Po pliku `clipeon.log` od razu widać, kiedy i dlaczego głos zniknął.

### Napis „Clipeon” z cząsteczek

- **Napis w rogu okna jest teraz złożony z drobnych kropek.** Przy starcie i za każdym razem, gdy okno wraca z zasobnika, kropki zlatują się z rozsypki w litery. Kursor rozsuwa je na boki, a kliknięcie w napis rozpryskuje je; po chwili wracają na miejsce.
- Kolorowa zorza na napisie zniknęła. Przełącznik „Kolorowy napis” w Ustawieniach nazywa się teraz „Napis „Clipeon” z cząsteczek”; po wyłączeniu napis jest zwykły, biały.
- Efekt działa także przy wyłączonych animacjach w Windowsie, a staje całkiem, gdy okno jest w tle, schowane albo otwarty jest edytor (zero pracy podczas gry).

## 1.4.8

Nowe powiadomienie po zapisie klipu.

- **Dymek z kadrem.** Po zapisie klipu albo filmu w rogu ekranu pojawia się kadr z końcówki nagrania z jego prawdziwą długością („0:30”), napis „Klip zapisany” i nazwa gry (w trybie pulpitu „Pulpit”). Nazwa pliku zniknęła.
- Wszystkie dymki są teraz lekko przezroczyste i mają na dole cienki pasek, który pokazuje, ile czasu zostało do zniknięcia. Dymki, które wiszą do kliknięcia (alarm, nowa wersja), paska nie mają.
- Gdy kadru nie da się wyciągnąć z pliku, dymek pokazuje sam tekst, jak dawniej. Na wolnym albo zajętym komputerze dymek czeka na kadr najwyżej 2,5 s, a ffmpeg do kadru ma niski priorytet, żeby nie zabierać procesora grze.
- Kadr działa z każdym formatem wideo (H.264, HEVC, AV1, 10 bit) i z plikami, w których klatki kluczowe są rzadziej niż co sekundę (wtedy bierze pierwszą klatkę).
- Spóźniony dymek nie zasłania nowszego: gdy w czasie wyciągania kadru przyjdzie kolejny zapis albo błąd, starszy dymek się nie pokazuje.
- Film w kilku częściach pokazuje długość całego filmu, a nie pierwszej części.
- Na Windows 10 (bez kroju „Segoe UI Variable”) dymki piszą zwykłym „Segoe UI” zamiast przypadkowego zastępczego kroju.

## 1.4.6

Odświeżony wygląd i pasek górny, który mieści się przy każdej szerokości okna.

- Nowy wygląd „mleczne szkło”: karty, menu i okienka są półprzezroczyste i rozmywają animowane tło ze znaków, które jest teraz jaśniejsze i przebija przez nie. Kolory i czarny motyw bez zmian. Kafelki klipów zostają pełne, żeby nie obciążać karty graficznej.
- Pasek górny nie rozjeżdża się, gdy pojawia się przycisk „Aktualizuj do X”: napisy na przyciskach chowają się wtedy odpowiednio wcześniej, a długi numer wersji jest ucinany wielokropkiem.
- Przy bardzo wąskim oknie (np. kafelek w menedżerze okien) pasek łamie się na dwa rzędy zamiast ucinać przyciski, a tytuły stron zmniejszają się razem z oknem.
- W przeglądarce bez rozmywania tła powierzchnie wracają do prawie pełnej czerni, więc wszystko zostaje czytelne.
- **Proste ustawienia.** Jakość gry i pulpitu to trzy przyciski (Lekka, Standard, Najwyższa / Płynna), a rozmiar filmów to Oryginał, Mniejszy albo Najmniejszy — bez liczb i opisów. Wybór ekranu widać tylko przy więcej niż jednym monitorze.
- **„Dla nerdów”**: przełącznik w prawym górnym rogu Ustawień. Po włączeniu wracają wszystkie opisy, klatki/s i Mb/s do wpisania, szacunek RAM i sekcja Zaawansowane. Działa od razu, bez zapisywania. Gdy klatki/s albo Mb/s nie pasują do żadnego przycisku, w prostym widoku podświetla się „Własne”.

## 1.4.5

- **Dźwięk gry osobno od Discorda.** Klip i film mają teraz trzy ścieżki: „Gra” (sama gra), „Discord i reszta”
  (rozmowa, muzyka, przeglądarka) i „Mikrofon”. W edytorze każdą wyciszysz albo ściszysz osobno, np. zapiszesz
  klip z grą, ale bez Discorda („Zapisz bez Discorda i reszty”). Gra to wybrana gra albo ostatnia gra na wierzchu;
  przełączenie się na chwilę na Discorda jej nie zmienia. Gdy żadnej gry nie widać, ścieżka „Gra” nagrywa cały
  dźwięk komputera. Zwykły odtwarzacz i Discord słyszą pierwszą ścieżkę „Wszystko razem”. Działa od Windows 10
  2004; można to wyłączyć w Ustawieniach („Gra osobno od Discorda”) i wrócić do jednej ścieżki.
- **Kopiuj klip i wklej na Discordzie.** Przycisk „Kopiuj” w podglądzie, po zapisie w edytorze i w menu klipu
  (albo Ctrl+C w podglądzie) wkłada plik do schowka — na Discordzie wystarczy Ctrl+V.
- **Znaczniki w filmach.** W trakcie filmu Alt+F8 (do zmiany w Ustawieniach) zaznacza ważną chwilę. Znaczniki
  są w pliku jako rozdziały, a w edytorze jako kreski na osi czasu: kliknięcie albo klawisze [ i ] skaczą do
  poprzedniego i następnego.
- **Film przetrwa awarię.** Gdy Clipeon albo komputer padnie w trakcie filmu, przy następnym starcie film jest
  składany z tego, co zdążyło się zapisać (do ostatnich 2 sekund), i pojawia się w bibliotece z dymkiem
  „Odzyskano przerwany film”.
- Nowe testy automatyczne: bufor powtórki, dzielenie strumienia na klatki, zegar dźwięku, ścieżki dźwięku przy
  zapisie i w edytorze, znaczniki i odzyskiwanie filmu.
- **Zamknięcie albo uruchomienie gry nie pokazuje już błędu dźwięku.** Gdy Windows zmienia albo przebudowuje
  urządzenie dźwięku (gra się zamyka lub startuje, podłączasz inne słuchawki, usługa dźwięku się restartuje),
  nagrywanie dźwięku musi otworzyć urządzenie od nowa. Dawniej Clipeon pokazywał wtedy czerwony błąd
  „Nie można nagrywać (dźwięk systemowy): 0x88890004” i wpisywał `[BŁĄD]` do dziennika, choć po sekundzie
  nagrywał dalej. Teraz kropka robi się na chwilę żółta z napisem „Przełączam…”, a w dzienniku zostaje
  zwykła informacja. Obraz nagrywa się przez cały czas. Błąd pojawia się
  dopiero wtedy, gdy urządzenia nie da się otworzyć przez 10 sekund.
- **Dźwięk po przełączeniu dalej zgadza się z obrazem.** Dawniej sekundowa dziura w dźwięku znikała z klipu,
  więc wszystko po niej było słychać o sekundę za wcześnie (w klipie zapisanym tuż po zamknięciu lub starcie
  gry). Teraz przełączenie trwa ułamek sekundy, a przerwa jest wypełniana ciszą.
- Przełączenie na inne domyślne urządzenie (np. słuchawki) też jest natychmiastowe i bez dziury w klipie.
- **Edytor: linia głośności nie przeskakuje.** Gdy złapało się ścieżkę „Gra” albo „Mikrofon” w innym miejscu
  niż linia, linia od razu skakała pod kursor (np. z 100% na prawie 200%). Teraz rusza z miejsca, w którym
  stoi, i przesuwa się o tyle, o ile ruszy się myszka. Etykieta z procentem przy 0% i 200% zsuwa się płynnie
  zamiast przeskakiwać nad linię i pod nią.
- **Edytor: wykres dźwięku stoi w miejscu.** Dawniej słupki rosły i malały razem z linią głośności. Teraz
  głośność zmienia ich jasność (0% blade, 200% najjaśniejsze), a wysokość tylko odrobinę.

Poprawki zgłoszone przez testerów (przygotowane jako 1.4.4, wydane razem w 1.4.5):


- **Jakość nagrywania w trzech kartach obok siebie: Gra, Pulpit i Filmy.** Klatki i Mb/s pulpitu były schowane
  w zwijanym wierszu „Tryb pulpitu”, więc tester ustawiał 60 kl./s w polu gry i pulpit dalej nagrywał w 30.
  Teraz każda karta ma własne gotowe ustawienia (z liczbami pod nazwą), pola podpisane „gry” / „pulpitu”
  i własny ekran, a karta trybu, który nagrywa, ma plakietkę „Nagrywa teraz”. Karta Filmy mówi, w jakiej
  jakości nagra się film, i ma wybór „Rozmiar filmów”.
- Pasek stanu u góry pokazuje, ile klatek naprawdę nagrywa („Nagrywa pulpit · 30 kl./s”), a przełączenie
  Gra/Pulpit mówi w dymku, z jaką jakością nagrywa nowy tryb.
- Uwaga, gdy ustawiono więcej klatek, niż ekran pokazuje (np. 200 kl./s na ekranie 144 Hz).
- **Duży przycisk „Zapisz zmiany” na środku dołu okna.** Pokazuje się, gdy coś zmienisz, razem z liczbą
  zmian i przyciskiem „Cofnij”; zmienione pola są zaznaczone.
- **Pytanie o niezapisane zmiany** przy przejściu do innej zakładki, otwarciu okna z ikony przy zegarze
  i zamknięciu okna: Zapisz / Nie zapisuj / Wróć do ustawień, z listą tego, co zmieniono.
- Poprawka: ponowne kliknięcie zakładki „Ustawienia” wczytywało formularz od nowa i kasowało niezapisane
  zmiany (wyglądało to tak, jakby mikrofon sam wracał do poprzedniego).
- **Przeciąganie z podglądu (np. na Discorda) nie zapisuje już klipu w bibliotece.** Przycięta wersja powstaje
  w folderze tymczasowym Clipeona i znika po dobie; Discord zdąży ją wysłać.
- **Mniej zgubionych klatek przy nagrywaniu pulpitu.** Przy 60 kl./s ok. 1% klatek było powtórzonych:
  przechwytywanie odrzucało klatki, które przyszły odrobinę za wcześnie, a zegar zapisu nie czekał na
  spóźnioną klatkę. Teraz próg to pół okresu klatki, a zapis czeka na nową klatkę do ćwierci okresu.
- Poprawka: przy ponownym uruchomieniu Clipeona mogły otworzyć się dwa okna, z czego jedno niedziałające.

## 1.4.3

Porządki w kodzie — bez zmian w działaniu programu.

- Szybszy start: lista enkoderów z ffmpeg jest pobierana raz (dawniej dwa razy, osobnym procesem ffmpeg).
- Mniej pracy przy nagrywaniu: każda zakodowana klatka obrazu i ramka dźwięku jest kopiowana w pamięci raz
  zamiast dwóch, a cisza w dźwięku nie zajmuje co chwilę nowej pamięci. Możliwości Windows Graphics Capture
  są sprawdzane raz na uruchomienie, a nie przy każdym odświeżeniu stanu.
- Dziennik: zapisane klipy, sprzątanie starych klipów i błędy otwierania okna, dymka i przeciągania trafiają
  teraz do `clipeon.log` (dawniej szły na niewidoczną konsolę).
- Krótszy i czytelniejszy kod (wspólne funkcje zamiast powtórzeń, poprawione mylące nazwy i komentarze).
- Poprawka: po chwilowej utracie obrazu w nagrywaniu „Desktop Duplication przez RAM” pierwsza klatka po
  powrocie mogła być czarna.
- Poprawka: przy szybkiej zmianie klipu w edytorze podgląd dźwięku mógł wczytać ścieżkę z poprzedniego klipu.
- Poprawka: gdy nie udało się uruchomić wątku odczytu obrazu, ffmpeg zostawał w tle aż do zamknięcia Clipeona.
- Nazwa gry na wierzchu jest czytana z pliku programu raz, a nie co sekundę.
- Poprawka: w trybie Pulpit dymki o aktualizacjach pokazywały się na ekranie z trybu Gra (teraz każdy dymek
  jest na nagrywanym ekranie).
- Poprawka: przerwany eksport GIF albo WebP zostawiał w folderze klipów plik `.gif.tmp` / `.webp.tmp`, którego
  sprzątanie nie usuwało.
- Poprawka: dwa eksporty tego samego klipu naraz mogły dostać tę samą nazwę i pisać do jednego pliku.
- Dziennik: błędy ustawiania ikony przy zegarze też trafiają do `clipeon.log`.

## 1.4.2

- **Powtórka nie przepada, gdy nagrywanie się wznawia.** Gdy gra (np. Fightcade) co chwilę przełącza tryb
  ekranu, nagrywanie na moment traci obraz i Clipeon uruchamia je od nowa — dawniej za każdym razem z pustym
  buforem, więc Alt+F10 dawał klip kilkusekundowy. Teraz nagrywanie wraca do tego samego bufora: klip ma pełną
  długość, a w miejscu przerwy jest krótki przeskok obrazu (dźwięk z przerwy jest wycinany, żeby zgadzał się
  z obrazem). Alt+F10 w trakcie wznawiania też zapisuje to, co już było nagrane.
- **Nowy sposób nagrywania: Desktop Duplication przez RAM.** Clipeon sam pobiera obraz z ekranu (bez
  ffmpeg i bez Windows Graphics Capture, więc **bez żółtej ramki** na Windows 10) i dorysowuje kursor. Gdy
  Windows na chwilę odbierze obraz (gra przełącza pełny ekran, okno UAC), nagrywanie się nie restartuje: do
  klipu idzie ostatnia klatka, a Clipeon w tle odzyskuje obraz — bez przeskoków i bez utraty powtórki.
  Na Windows 10 Clipeon przechodzi na niego przy pierwszej utracie obrazu przez zwykłe Desktop Duplication
  (bez restartowania w kółko) i zapamiętuje to dla tego ekranu, więc po restarcie komputera od razu
  nagrywa w ten sposób; działa z każdym enkoderem. Można go też
  wybrać na stałe w Ustawieniach → Zaawansowane.
- Gdy Desktop Duplication gubi obraz raz za razem, a każdy inny sposób nagrywania rysowałby żółtą ramkę,
  Clipeon zostaje przy nagrywaniu bez ramki, dopóki ono startuje.
- W dzienniku przy awarii nagrywania są trzy ostatnie komunikaty ffmpeg zamiast jednego (łatwiej znaleźć przyczynę).
- **Żółta ramka nie zostaje już na stałe po zmianie trybu ekranu (NVIDIA i inne karty).** Gdy gra albo
  Windows przełączał tryb ekranu, nagrywanie Desktop Duplication na chwilę traciło obraz. Clipeon brał to za
  awarię enkodera, sprawdzał go od nowa akurat w trakcie zmiany trybu, uznawał, że enkoder nie bierze obrazu
  z karty, i do końca uruchomienia nagrywał przez Windows Graphics Capture — na Windows 10 z żółtą ramką
  wokół ekranu. Teraz enkoder, który już działał, nie jest za to obwiniany: Clipeon ponawia Desktop
  Duplication, a gdy na chwilę musi przejść na tryb zgodności, wraca na drogę bez ramki, gdy tylko ekran
  znów da obraz.

## 1.4.1

- **Tło płynie jak dym albo tusz w wodzie.** Ruch myszki wlewa jasne znaki i popycha „płyn” pod tłem: znaki
  ciągną się za kursorem, zawijają w wiry i powoli się rozmywają (prawdziwa symulacja płynu, liczona tylko
  wokół miejsca, gdzie coś płynie). Myszka, która stoi, niczego nie dolewa, więc efekt sam gaśnie. Kolory bez zmian.
- Długość filmów w bibliotece pokazuje godziny („1:06:52” zamiast „66:52”).
- „Klatki i jakość” w Ustawieniach: pola leżą pod nazwą, więc nazwa nie łamie się już w wąskiej kolumnie.
- Nowe zrzuty ekranu w README.

## 1.4.0

- **Filmy — długie nagrywanie.** Nowy przycisk „Nagraj film” na pasku (i w menu ikony przy zegarze) albo skrót
  **Alt+F9** zaczyna nagrywanie bez limitu czasu; to samo kończy film. Na przycisku tyka czas nagrania.
  Filmy mają własną zakładkę **Filmy** obok Klipów, zapisują się do tego samego folderu jako
  `Clipeon_Film_…mp4`, mają te same ścieżki dźwięku co klipy (razem, Gra, Mikrofon) i otwierają się
  w edytorze, więc da się z nich wyciąć klip albo GIF.
  - Film nie obciąża gry dodatkowo: korzysta z tego samego obrazu, który Clipeon i tak nagrywa do bufora.
    Klipy (Alt+F10) działają w trakcie filmu jak zwykle.
  - Automatyczne sprzątanie nigdy nie usuwa filmów.
  - Film kończy się sam, gdy na dysku zostaje mniej niż 500 MB, gdy zmienisz ustawienia nagrywania albo
    zamkniesz Clipeona — i zawsze zapisuje to, co zdążył nagrać. Skrót filmu zmienisz (albo usuniesz)
    w Ustawieniach → Zapisywanie klipów.
- **Mniejsze filmy.** Ustawienia → Zapisywanie klipów → „Rozmiar filmów”: po zakończeniu nagrania Clipeon
  może zapisać film od nowa jako HEVC (ok. połowa rozmiaru) albo AV1 (ok. jedna trzecia). Robi to karta
  graficzna, w tle i z niskim priorytetem, więc nagrywanie nie jest przez to cięższe; godzina filmu to
  zwykle kilka–kilkanaście minut. Postęp widać w bibliotece, a do końca film leży tam w pełnej jakości.
  Opcje pojawiają się tylko wtedy, gdy karta umie dany format. Domyślnie film zostaje bez zmian.
- **Żółta ramka przy zmianie pełny ekran ↔ okno.** Gdy gra przełączała tryb ekranu, Desktop Duplication
  na chwilę gubiło obraz, a Clipeon po trzech takich potknięciach przechodził na stałe na tryb zgodności,
  który na Windows 10 rysuje żółtą ramkę. Teraz Clipeon po prostu ponawia Desktop Duplication, aż ekran się
  uspokoi. Jeśli naprawdę nie działa dłużej niż 30 s, przechodzi na inny sposób tylko na chwilę i sam wraca
  do Desktop Duplication (pierwsza próba po minucie). Zapamiętany „sposób z ramką” nie wygrywa już
  z działającym Desktop Duplication po ponownym uruchomieniu.
- W Ustawieniach → Zaawansowane widać, którym sposobem Clipeon przechwytuje obraz **w tej chwili**.
  Zniknęły napisy o żółtej ramce (także z listy sposobów).
- **Ustawianie skrótu nie zapisuje już klipów.** Gdy klikniesz pole skrótu, skróty Clipeona są wyłączone,
  dopóki nie wciśniesz nowej kombinacji, nie anulujesz (Esc) albo nie przejdziesz do innego okna.
- **Podgląd wciskanych klawiszy.** Przy ustawianiu skrótu pole pokazuje na szaro to, co już trzymasz
  („Ctrl + Shift + …”), a gotowy skrót robi się biały.
- **Animowane tło.** Większość okna jest czarna, a tu i tam leżą plamy napisu CLIPEON, które na brzegach
  rzedną w plusy, dwukropki i rozproszone kropki. Plamy bardzo powoli zmieniają kształt i przy każdym
  uruchomieniu układają się inaczej. Ruch myszki zostawia smugę gęstych znaków: im szybszy ruch, tym
  jaśniejsza, a przy powolnym prawie jej nie widać. Smuga nigdzie nie leci — strzępi się i powoli gaśnie tam,
  gdzie powstała, więc gdy myszka stoi, efekt sam znika. Nad przyciskami, ustawieniami i klipami smuga nie
  powstaje. Tło działa tylko wtedy, gdy okno Clipeona jest otwarte i aktywne (w grze nie kosztuje nic),
  a wyłączysz je w Ustawieniach → System → „Animowane tło”.
- **Napis „Clipeon” z zorzą** — po białych literach wędrują kolorowe plamy (napis nie jest już pogrubiony).
  Kolory wyłączysz w Ustawieniach → System → „Kolorowy napis Clipeon”.
- **Ustawienia czytelniej.** Listy wyboru i pola skrótów leżą pod opisem i zajmują szerokość karty (opis nie
  jest już ściśnięty w wąską kolumnę). „Zaawansowane” są zaraz pod „Systemem” i widać je bez rozwijania.
  „Ikona zawsze widoczna przy zegarze” nazywa się teraz „Ikona zawsze widoczna na pasku zadań”.
- **Suwak „Ile ostatnich sekund zapisywać”** jest na całą szerokość karty, ma kreski co minutę i przy
  przeciąganiu przyskakuje do równych wartości (30 s, 1 min, 1 min 30 s…). Strzałki dalej zmieniają co 5 s.
- Zniknęło ustawienie „Edytor zaczyna od: Z moim głosem / Bez głosu”. Edytor zawsze zaczyna z głosem,
  a mikrofon wyciszasz przyciskiem przy jego ścieżce.
- **Okno bez ramki.** Treść i tło sięgają do brzegów okna, a pasek z zakładkami oddziela tylko cienka linia.
- Okno otwiera się trochę szersze (1200 px), żeby pasek z nową zakładką i przyciskiem filmu się mieścił.
- **Poprawka:** ponowne uruchomienie po instalacji aktualizacji nie jest już zapisywane w dzienniku jako
  „uruchomiony ponownie po awarii”.

## 1.3.9

- **GIF i WebP z klipu.** W edytorze nowy wybór „Format: MP4 | GIF | WebP”. Animacja jest zapętlona
  (na Discordzie gra w kółko), bez dźwięku i ma najwyżej 15 s (krótsza — dowolnie). Opcja
  „Do 10 MB (Discord)” sama zmniejsza płynność, rozmiar i liczbę kolorów, aż plik się zmieści.
- **Kadrowanie obrazu.** Przycisk kadru przy odtwarzaniu (albo klawisz `C`): ramkę na obrazie przesuwasz
  i rozciągasz dowolnie, z opcjonalnymi proporcjami 16:9, 9:16 i 1:1. Kadr działa przy zapisie MP4, GIF i WebP.
- **Ścieżki dźwięku w edytorze.** Pod osią czasu są dwie ścieżki, „Gra” i „Mikrofon”, z wykresem, na którym
  widać, w którym momencie klipu co słychać. Linię na ścieżce przeciągasz w górę lub w dół (0–200%, obok
  procent), ikona przy nazwie wycisza ścieżkę, dwuklik wraca do 100%, kliknięcie przewija klip. Zastępuje to
  suwaki „Głośność” i przyciski „Mój głos”.
- **Głośność słychać od razu** — zmiana na ścieżce działa już w podglądzie, także powyżej 100%.
- **Przekreślony mikrofon przy statusie** („Nagrywa”), gdy Clipeon nie nagrywa mikrofonu.
- **Przewijanie klawiaturą:** `←` / `→` o 5 s, `,` / `.` (czyli `<` / `>`) o jedną klatkę.
- **Pełny ekran:** wysokie przyciemnienie pod sterowaniem, więc przyciski i oś czasu widać na każdym obrazie.
  Kadrowanie i ścieżki dźwięku chowają się na czas pełnego ekranu i wracają po wyjściu.
- **„Zachowaj oryginał” zamiast „Zastąp oryginał”.** Domyślnie zapisana wersja zastępuje oryginał
  (oryginał trafia do Kosza, bez okienka z pytaniem). Zaznacz „Zachowaj oryginał”, żeby zapisać obok.
- **Płynniejszy podgląd 60 FPS:** bez rozmycia tła pod odtwarzaczem. `Ctrl+Shift+D` w podglądzie pokazuje,
  ile klatek na sekundę naprawdę wyświetla okno.
- **Poprawka: tryb Pulpit czekał na grę.** Gra wybrana w trybie Gra nie zatrzymuje już nagrywania pulpitu.
- **Poprawka: gry, które chowają okno** (np. emulatory przy przełączaniu pełnego ekranu), nie są już brane
  za zamknięte — Clipeon sprawdza, czy działa proces, i daje grze 10 s zapasu, zanim wyrzuci bufor.
- **Poprawka: Desktop Duplication po zmianie trybu ekranu w grze.** Taki błąd jest teraz chwilowy: Clipeon
  od razu wznawia nagrywanie tym samym enkoderem, a po trzech takich awariach w 2 minuty przechodzi na
  Windows Graphics Capture. Czerwony błąd nie wisi już w czasie czekania na grę.
- **Poprawka: suwak „Ile ostatnich sekund” nie skacze** w górę i w dół przy przesuwaniu.
- W ustawieniach (Zaawansowane) podpowiedź, jak pozbyć się żółtej ramki wokół ekranu na Windows 10.

## 1.3.4

- **Okno znowu działa od startu.** W 1.3.2 jeden błąd w oknie zatrzymywał je zaraz po uruchomieniu:
  status zostawał na „Łączenie…”, znikały przyciski minimalizuj / powiększ / zamknij, nie dało się wybrać
  mikrofonu ani zapisać ustawień. Teraz Clipeon od razu pokazuje „Nagrywa”, bez klikania.
- **Wybór gry na pasku.** W trybie Gra obok przełącznika jest przycisk z nazwą gry, który rozwija listę
  działających gier i programów (oraz „Automatycznie”). Wybór działa od razu. W trybie Pulpit w tym miejscu
  jest jak dotąd wybór ekranu. Pole „Gra” zniknęło z ustawień.
- **Mikrofon:** lista urządzeń jest zawsze aktywna, a wybranie mikrofonu sam go włącza.
  W dzienniku widać, ile mikrofonów znalazł Windows.
- **„Mój głos” prościej:** w edytorze dwa przyciski „Z moim głosem | Bez mojego głosu” zamiast przełącznika,
  a w ustawieniach „Edytor zaczyna od: Z moim głosem | Bez głosu”.
- **„Zaawansowane”** to zwijany wiersz w karcie, tak jak reszta ustawień.
- Przyciski jakości obrazu („Lekka / Standard / Najwyższa”) są pod opisem i już go nie ściskają.
- **Szybszy start nagrywania na kartach AMD.** h264_amf nie przyjmuje obrazu prosto z karty (DDA, WGC), więc
  Clipeon sprawdza to jedną krótką próbą, pamięta wynik do zmiany sterownika lub ffmpeg i od razu nagrywa
  trybem zgodności. Nagrywanie rusza po około 1 s zamiast po kilku sekundach nieudanych prób.
- **Poprawne kolory w plikach HEVC z karty AMD:** plik ma znaczniki BT.709 zamiast „RGB”, więc odtwarzacze
  nie przekłamują barw.
- Porządki w kodzie i nowy automatyczny test okna, który łapie błędy takie jak ten z 1.3.2.

## 1.3.2

- **Widać, jaka gra się nagrywa** — przy statusie, w podpowiedzi ikony przy zegarze i przy zapisanym klipie
  w bibliotece. Nazwa bierze się z okna na wierzchu nagrywanego ekranu.
- **Można wybrać grę do nagrywania** (Ustawienia → Nagrywanie → „Nagrywaj”). Przy wybranej grze bufor działa
  tylko wtedy, gdy gra jest uruchomiona, a poza tym Clipeon czeka i nie zużywa procesora.
  Uwaga: nagrywany jest cały ekran, więc wybór gry decyduje o tym, *kiedy* Clipeon nagrywa.
- **Można wybrać mikrofon** zamiast zawsze domyślnego systemowego. Gdy wybrany mikrofon jest odłączony,
  Clipeon nagrywa z domyślnego i wraca do wybranego, gdy ten się pojawi.
- **Klipy trafiają do podfolderów z miesiącem** (`2026-11`, `2026-12`…). Biblioteka i automatyczne porządki
  widzą zarówno je, jak i starsze klipy leżące luzem w folderze.
- **Pełny ekran w podglądzie klipu**: przycisk przy odtwarzaniu, klawisz `F` albo podwójne kliknięcie w obraz.
  Sterowanie chowa się po chwili bez ruchu myszy, a `Esc` wychodzi najpierw z pełnego ekranu.
- **Nowy dźwięk po zapisaniu klipu** („Kropla”) i pasujący do niego dźwięk błędu.
- **Ustawienia zajmują o połowę mniej miejsca**: zamiast kart z opisami jest wiersz na ustawienie
  (nazwa z lewej, pole z prawej), dwie kolumny w szerokim oknie, a format wideo, sposób przechwytywania
  i diagnostyka siedzą w zwijanej sekcji „Zaawansowane”.
- Logo „Clipeon” jest odrobinę większe i grubsze.

## 1.3.1

- Przesuwane podświetlenie zakładek i przełącznika Gra | Pulpit działa też wtedy, gdy w Windows są wyłączone
  animacje (wtedy jest tylko trochę szybsze).

## 1.3.0

**Tryb pulpitu**
- Na pasku u góry jest przełącznik **Gra | Pulpit** i wybór ekranu (także w menu ikony przy zegarze).
  Pulpit ma własny ekran i własne ustawienia (domyślnie 30 FPS i 12 Mb/s), więc przełączanie nie rusza ustawień gry.
- Klipy z pulpitu mają nazwy `Clipeon_Pulpit_…` i znaczek „Pulpit” w bibliotece.
- Dymki Clipeona nie trafiają do nagrania.

**Mniej pracy dla procesora**
- Obraz zostaje na karcie graficznej: przechwytuje go FFmpeg (Desktop Duplication albo Windows Graphics Capture)
  i od razu koduje enkoder karty, bez kopiowania każdej klatki przez pamięć RAM. Stary sposób zostaje jako
  „tryb zgodności”. Clipeon sam przechodzi na następny sposób, gdy któryś nie działa, i zapamiętuje ten, który działa.
- Dźwięk czeka na dane od Windows zamiast sprawdzać je co 10 ms.
- Gdy enkoder nie nadąża za grą, Clipeon przechodzi na lżejsze ustawienia kodowania i mówi o tym raz.
- Co minutę dziennik zapisuje, ile procesora zużywa Clipeon z FFmpeg i ile klatek zakodował.

**Więcej kart i komputerów**
- Enkodery są sprawdzane w prawdziwej rozdzielczości ekranu, a wyniki zostają zapamiętane do zmiany sterownika
  (szybszy start). Za duży ekran dla H.264 nagrywa się w HEVC albo w zmniejszonej rozdzielczości.
- Nowe enkodery zapasowe: sprzętowy przez Windows (Media Foundation) i OpenH264.
- Klipy mają poprawnie opisane kolory (BT.709), więc nie wyglądają na wyblakłe w odtwarzaczach.
- Monitor z HDR: Ustawienia mówią, że klip będzie w zwykłych kolorach (SDR).
- Wybrany monitor jest rozpoznawany po stałym identyfikatorze, a nie tylko po numerze, który Windows potrafi zmienić.
  Gdy monitor jest odłączony, Clipeon nagrywa główny i wraca do wybranego, gdy ten znów się pojawi.
- Okno UAC i ekran blokady nie wywołują już alarmu od razu: Clipeon czeka do minuty, aż ekran znów będzie dostępny.
- Nowe ustawienie „Sposób przechwytywania obrazu” (Automatycznie / Desktop Duplication / Windows Graphics Capture /
  tryb zgodności) na wypadek kłopotów.

**Zgłaszanie błędów**
- Przycisk **Kopiuj diagnostykę** (w Ustawieniach i na czerwonym pasku) kopiuje opis sprzętu, ustawień
  i ostatnich zdarzeń do wklejenia w zgłoszeniu. Nic nie jest wysyłane automatycznie.

**Wygląd**
- Podświetlenie zakładek Klipy/Ustawienia i przełącznika Gra | Pulpit płynnie przesuwa się na wybraną opcję.

**Poprawki**
- „Zastąp oryginał” w edytorze jest dostępne przy każdej zmianie (np. sama kompresja do 10 MB albo inna głośność),
  a nie tylko po przycięciu.
- Bufor można ustawić od 5 s do 10 min (suwak kończył się na 5 min).
- Pliki tymczasowe i opisy w programie używają już nazwy Clipeon zamiast Clipper.

## 1.2.0

**Aktualizacje**
- **Aktualizacja jednym kliknięciem:** Clipeon sam sprawdza, czy jest nowa wersja, i pokazuje przycisk
  „Aktualizuj” (w oknie, w ustawieniach i w menu ikony przy zegarze). Po kliknięciu sam pobiera instalator,
  sprawdza jego podpis, instaluje go i uruchamia się ponownie — bez wchodzenia na stronę GitHuba.
  O nowej wersji znalezionej w tle informuje też dymek (raz na wersję).

**Nagrywanie u każdego**
- Działa też na starszym Windows 10: gdy system nie pozwala wyłączyć żółtej ramki przechwytywania
  (albo nie obsługuje innych nowszych opcji), Clipeon nagrywa dalej z ustawieniami domyślnymi zamiast przerywać.
- Karty NVIDIA: FFmpeg w zestawie działa ze sterownikami od wersji 570 (wcześniej wymagał 610 i przy starszym
  sterowniku nagrywanie spadało na procesor). Przy za starym sterowniku Clipeon pokazuje, że trzeba go zaktualizować.
- Kilka kart graficznych (np. grafika w procesorze i osobna karta): Clipeon koduje na najmocniejszej.
- Sterowniki: wersja każdej karty trafia do dziennika, a zmiana sterownika jest odnotowana. Gdy enkoder
  przestanie działać (np. po aktualizacji sterownika), Clipeon sprawdza go od nowa i w razie potrzeby bierze inny.
- Wykrywanie enkoderów jest odporniejsze: więcej czasu na odpowiedź karty przy starcie Windows, druga próba
  i przyczyna w dzienniku, gdy enkoder nie działa.
- Jakość dopasowana do ekranu: ustawienie dotyczy 1080p, przy 1440p i 4K Clipeon sam podnosi bitrate.

**Bezpieczeństwo klipów**
- Brak miejsca na dysku nie zostawi uszkodzonego klipu: Clipeon sprawdza wolne miejsce przed zapisem,
  zapisuje do pliku tymczasowego i nadaje nazwę dopiero po udanym zapisie. To samo przy przycinaniu i zmniejszaniu.
- Po awarii Clipeon sam uruchamia się ponownie i wraca do nagrywania (z dymkiem, że wrócił).

## 1.1.0

- Nowa nazwa: **Clipeon** (wcześniej Clipper). Instalator sam usuwa starą wersję, a Clipeon przejmuje
  ustawienia, autostart i folder z klipami — nic nie trzeba robić ręcznie.
- Nowe klipy mają nazwy `Clipeon_RRRR-MM-DD_GG-MM-SS.mp4`; dotychczasowe zostają bez zmian.
- Repozytorium: https://github.com/Atsuieon/Clipeon (stary adres przekierowuje).

## 1.0.0 — pierwsze wydanie (jako Clipper)

- Nagrywanie w tle ostatnich 10–300 s gry (domyślnie 30 s) i zapis klipu jednym skrótem (domyślnie Alt+F10).
- Kodowanie na karcie graficznej: AMD AMF, NVIDIA NVENC, Intel Quick Sync — wykrywane automatycznie;
  awaryjnie procesor (Windows Media Foundation). Formaty H.264, HEVC i AV1.
- Dźwięk z gry i mikrofon jako osobne ścieżki (plus wspólny miks).
- Biblioteka klipów z podziałem na dni, miniaturami, zaznaczaniem wielu klipów i usuwaniem do Kosza.
- Edytor: przycinanie, zmniejszanie do 10 / 20 / 50 / 100 MB, głośność gry i mikrofonu, „z moim głosem / bez”,
  przeciąganie gotowego pliku prosto do Discorda, Eksploratora lub przeglądarki.
- Dźwięk i powiadomienie w rogu ekranu po zapisie (nie zabiera fokusu z gry).
- Strażnik nagrywania: sam wznawia nagrywanie po awarii enkodera, zmianie rozdzielczości czy uśpieniu komputera;
  alarm, gdy nagrywanie nie działa, i dziennik zdarzeń.
- Automatyczne porządki w folderze klipów (opcjonalnie).
- Sprawdzanie aktualizacji na GitHubie (można wyłączyć).
- Instalator krok po kroku (bez uprawnień administratora), FFmpeg w zestawie.
