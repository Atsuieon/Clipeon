// Słownik polski → angielski. Plik jest zwykłym skryptem okna (bez pobierania w trakcie działania),
// a rdzeń wczytuje ten sam plik przy kompilacji (src/jezyk.rs): JSON po „SLOWNIK_EN =” aż do ostatniego nawiasu.
window.SLOWNIK_EN = {
 "_opis": "Słownik polski → angielski dla okna (jezyk.js) i rdzenia (src/jezyk.rs). Klucz = polski tekst z okna albo z kodu Rust, „wzory” = wyrażenia regularne z $1, $2 (części są tłumaczone dalej).",
 "teksty": {
  "Minimalizuj": "Minimize",
  "Maksymalizuj": "Maximize",
  "Przywróć": "Restore",
  "Zamknij": "Close",
  "Klipy": "Clips",
  "Filmy": "Films",
  "Ustawienia": "Settings",
  "Co nagrywać": "What to record",
  "Nagrywanie gry: ustawienia z karty „Ekran gry”": "Game recording: settings from the “Game screen” card",
  "Gra": "Game",
  "Pulpit": "Desktop",
  "Nagrywanie pulpitu: osobny ekran, mniej klatek i mniejsze pliki": "Desktop recording: separate screen, fewer frames and smaller files",
  "Łączenie…": "Connecting…",
  "Mikrofon nie jest nagrywany — włączysz go w Ustawieniach → Dźwięk": "The microphone is not being recorded — turn it on in Settings → Audio",
  "Spróbuj ponownie": "Try again",
  "Pokaż dziennik": "Show log",
  "Kopiuje opis sprzętu, ustawień i ostatnich zdarzeń — wklej go do zgłoszenia błędu": "Copies a description of your hardware, settings and recent events — paste it into a bug report",
  "Kopiuj diagnostykę": "Copy diagnostics",
  "Odśwież": "Refresh",
  "Zaznaczone klipy": "Selected clips",
  "Zaznacz wszystko": "Select all",
  "Odznacz": "Deselect",
  "Brak klipów": "No clips yet",
  "Brak filmów": "No films yet",
  "Nagrywanie zacznie się od nowa": "Recording will start over",
  "Zmień": "Change",
  "Zapisz klip i zmień": "Save clip and change",
  "Zapisano. Nagrywanie trwa dalej.": "Saved. Recording continues.",
  "Pokazuje opisy, liczby klatek i Mb/s oraz ustawienia zaawansowane": "Shows descriptions, frame rates, Mb/s and advanced settings",
  "Dla nerdów": "For nerds",
  "Jakość nagrywania": "Recording quality",
  "„Gra” i „Pulpit” to przełącznik u góry okna. Każdy tryb ma własne klatki i jakość — zmieniasz tylko kartę, w której klikasz.": "“Game” and “Desktop” is the switch at the top of the window. Each mode has its own frame rate and quality — you only change the card you click in.",
  "Klipy, gdy u góry wybrane jest „Gra”": "Clips when “Game” is selected at the top",
  "Nagrywa teraz": "Recording now",
  "Gotowe ustawienia gry": "Game presets",
  "Klatki/s gry": "Game fps",
  "Mb/s gry": "Game Mb/s",
  "Ekran gry": "Game screen",
  "Dotyczy ekranu 1080p — przy 1440p i 4K Clipeon sam podnosi Mb/s.": "For a 1080p screen — at 1440p and 4K Clipeon raises Mb/s by itself.",
  "Klipy, gdy u góry wybrany jest „Pulpit”": "Clips when “Desktop” is selected at the top",
  "Gotowe ustawienia pulpitu": "Desktop presets",
  "Klatki/s pulpitu": "Desktop fps",
  "Mb/s pulpitu": "Desktop Mb/s",
  "Ekran pulpitu": "Desktop screen",
  "Długie nagrania przyciskiem „Nagraj film”": "Long recordings with the “Record film” button",
  "Rozmiar pliku": "File size",
  "Rozmiar filmów": "Film size",
  "Po nagraniu Clipeon w tle zapisuje film od nowa w mniejszym formacie. Do tego czasu film jest w bibliotece w pełnej jakości.": "After recording, Clipeon re-encodes the film into a smaller format in the background. Until then the film is in the library in full quality.",
  "Nagrywanie": "Recording",
  "Ile ostatnich sekund zapisywać": "How many last seconds to save",
  "Dźwięk": "Audio",
  "Dźwięk z gry i komputera": "Game and computer audio",
  "Zapisuje się osobno od głosu, więc w edytorze ściszysz jedno albo drugie.": "Saved separately from your voice, so in the editor you can turn down either one.",
  "Gra osobno od Discorda": "Game separate from Discord",
  "Dwie ścieżki: sama gra oraz Discord i reszta komputera. W edytorze wyciszysz Discorda, a grę zostawisz.": "Two tracks: the game alone, and Discord plus the rest of the computer. In the editor you can mute Discord and keep the game.",
  "Mój mikrofon": "My microphone",
  "Który mikrofon": "Which microphone",
  "Który mikrofon nagrywać": "Which microphone to record",
  "Zapisywanie klipów": "Saving clips",
  "Skrót do zapisania klipu": "Shortcut to save a clip",
  "Kliknij i wciśnij nową kombinację (Esc anuluje). W tym czasie skróty Clipeona są wyłączone.": "Click and press a new combination (Esc cancels). Clipeon's shortcuts are off meanwhile.",
  "Skrót do nagrywania filmu": "Shortcut to record a film",
  "Zaczyna i kończy długie nagrywanie. Filmy znajdziesz w zakładce Filmy. Delete albo Backspace usuwa skrót.": "Starts and stops a long recording. Films are in the Films tab. Delete or Backspace removes the shortcut.",
  "Bez skrótu": "No shortcut",
  "Skrót znacznika w filmie": "Film marker shortcut",
  "W trakcie filmu zaznacza ważną chwilę. W edytorze kliknij kreskę znacznika na osi czasu albo naciśnij [ lub ], żeby do niej skoczyć.": "Marks an important moment during a film. In the editor click the marker line on the timeline or press [ or ] to jump to it.",
  "Gdzie zapisywać klipy": "Where to save clips",
  "Nowe klipy trafiają do podfolderów z miesiącem, np. 2026-11.": "New clips go into monthly subfolders, e.g. 2026-11.",
  "Zmień folder…": "Change folder…",
  "Dźwięk po zapisaniu": "Sound after saving",
  "Żebyś wiedział, że się udało, bez wychodzenia z gry.": "So you know it worked without leaving the game.",
  "Powiadomienie w rogu ekranu": "Notification in the screen corner",
  "Usuwaj klipy starsze niż": "Delete clips older than",
  "Stare klipy idą do Kosza, więc da się je przywrócić.": "Old clips go to the Recycle Bin, so you can restore them.",
  "Liczba dni": "Number of days",
  "dni": "days",
  "Klipy zajmą najwyżej": "Clips take up at most",
  "Limit w GB": "Limit in GB",
  "System": "System",
  "Uruchamiaj razem z Windows": "Start with Windows",
  "Uruchamiaj razem z macOS": "Start with macOS",
  "Clipeon działa w tle jako ikona na pasku menu u góry ekranu.": "Clipeon runs in the background as an icon in the menu bar at the top of the screen.",
  "Clipeon działa w tle jako ikona na pasku zadań, obok zegara.": "Clipeon runs in the background as an icon on the taskbar, next to the clock.",
  "Ikona zawsze widoczna na pasku zadań": "Icon always visible on the taskbar",
  "Obok zegara, a nie schowana pod strzałką „^”.": "Next to the clock, not hidden under the “^” arrow.",
  "Sprawdzaj, czy jest nowa wersja": "Check for new versions",
  "Raz dziennie pytamy GitHuba. To jedyne połączenie z internetem — klipy nigdy nie opuszczają komputera.": "Once a day we ask GitHub. That is the only internet connection — clips never leave your computer.",
  "Animowane tło": "Animated background",
  "Znaki w tle okna i smuga, którą zostawia ruch myszki. Działa tylko, gdy okno Clipeona jest otwarte i aktywne.": "Characters in the window background and a trail left by the mouse. Runs only while the Clipeon window is open and active.",
  "Napis „Clipeon” z cząsteczek": "“Clipeon” title made of particles",
  "Napis w rogu okna złożony z kropek: zlatują się przy otwarciu okna, odsuwają przed kursorem i rozpryskują po kliknięciu. Po wyłączeniu napis jest zwykły.": "The title in the window corner made of dots: they fly in when the window opens, move away from the cursor and scatter on click. When off, the title is plain.",
  "Aktualizacja": "Update",
  "Sprawdź teraz": "Check now",
  "Aktualizuj teraz": "Update now",
  "Zaawansowane": "Advanced",
  "Format wideo": "Video format",
  "Sposób przechwytywania obrazu": "Screen capture method",
  "Zostaw „Automatycznie”, chyba że nagrania się zacinają albo są czarne.": "Leave “Automatic” unless recordings stutter or are black.",
  "Automatycznie (polecane)": "Automatic (recommended)",
  "Desktop Duplication — najlżejszy": "Desktop Duplication — lightest",
  "Desktop Duplication przez RAM — bez ramki, odporny na zmiany ekranu": "Desktop Duplication via RAM — no border, survives screen changes",
  "Tryb zgodności": "Compatibility mode",
  "Podpis Clipeona w pliku": "Clipeon tag in the file",
  "Dopisuje do klipu „Clipped with Clipeon” (widać to we właściwościach pliku). Wyłącz, jeśli nie chcesz.": "Adds “Clipped with Clipeon” to the clip (you can see it in the file properties). Turn it off if you don't want it.",
  "Szukaj gry…": "Search games…",
  "Szukaj gry": "Search games",
  "Pokaż wszystkie gry": "Show all games",
  "Kiedykolwiek": "Any time",
  "Ostatnie 7 dni": "Last 7 days",
  "Ostatnie 30 dni": "Last 30 days",
  "Kiedy nagrane": "When recorded",
  "Poprzedni miesiąc": "Previous month",
  "Następny miesiąc": "Next month",
  "Pn": "Mo", "Wt": "Tu", "Śr": "We", "Cz": "Th", "Pt": "Fr", "So": "Sa", "Nd": "Su",
  "Ulubione": "Favorites",
  "Dodaj do ulubionych": "Add to favorites",
  "Usuń z ulubionych": "Remove from favorites",
  "Gry": "Games",
  "Nie ma takiej gry": "No such game",
  "Nic nie pasuje": "Nothing matches",
  "Zmień szukanie albo wyczyść filtry.": "Change the search or clear the filters.",
  "Wyczyść filtry": "Clear filters",
  "Zgłaszanie problemów": "Reporting problems",
  "Kopiuje opis sprzętu, ustawień i ostatnich zdarzeń. Nic nie jest wysyłane automatycznie.": "Copies a description of your hardware, settings and recent events. Nothing is sent automatically.",
  "· by": "· by",
  "Clipeon jest darmowy i taki zostanie. Jeśli chcesz pomóc, postaw kawę na Ko-fi (otworzy się w przeglądarce).": "Clipeon is free and will stay free. If you want to help, buy a coffee on Ko-fi (opens in your browser).",
  "Cofnij": "Undo",
  "Zapisz zmiany": "Save changes",
  "Zapisać zmiany?": "Save changes?",
  "Te ustawienia są zmienione, ale jeszcze niezapisane. Bez zapisu Clipeon nagrywa dalej po staremu.": "These settings are changed but not saved yet. Without saving, Clipeon keeps recording the old way.",
  "Wróć do ustawień": "Back to settings",
  "Nie zapisuj": "Don't save",
  "Zapisz": "Save",
  "Kliknij: odtwórz / pauza · Przeciągnij: wrzuć plik do Discorda, Eksploratora lub przeglądarki": "Click: play / pause · Drag: drop the file into Discord, Explorer or a browser",
  "Pełny ekran (F)": "Full screen (F)",
  "Kadruj obraz (C)": "Crop the picture (C)",
  "Kliknij, żeby przewinąć": "Click to seek",
  "Początek klipu (strzałki przesuwają)": "Clip start (arrow keys move it)",
  "Koniec klipu (strzałki przesuwają)": "Clip end (arrow keys move it)",
  "Przycinanie": "Trimming",
  "Początek tutaj": "Start here",
  "Koniec tutaj": "End here",
  "Cały klip": "Whole clip",
  "Format": "Format",
  "Format zapisu": "Save format",
  "Zapętlony, bez dźwięku, do 15 s": "Looping, no sound, up to 15 s",
  "Zapętlony, bez dźwięku, do 15 s — mniejszy niż GIF": "Looping, no sound, up to 15 s — smaller than GIF",
  "Kadr": "Crop",
  "Proporcje kadru": "Crop proportions",
  "Dowolny": "Free",
  "Bez kadru": "No crop",
  "Wróć do listy klipów (Esc)": "Back to the clip list (Esc)",
  "Przywraca cały klip, głośność 100%, bez kadru, ściszeń i rozmyć, MP4 bez zmiany rozmiaru": "Restores the whole clip, 100% volume, no crop, no quiet parts or blurs, MP4 at the original size",
  "Cofnij wszystko": "Undo all",
  "Poprzedni klip": "Previous clip",
  "Następny klip": "Next clip",
  "Zaznacz, co rozmyć": "Select what to blur",
  "Prędkość odtwarzania": "Playback speed",
  "Rozmyj fragment obrazu (B)": "Blur part of the picture (B)",
  "Fragment": "Selection",
  "Początek": "Start",
  "Koniec": "End",
  "Cały": "Whole",
  "cały klip": "whole clip",
  "Ściszone fragmenty": "Quieter parts",
  "Przeciągnij brzeg żółtego pola, żeby zmienić czas. Kliknij pole, żeby zmienić głośność.": "Drag an edge of the yellow area to change the time. Click the area to change the volume.",
  "Przeciągnij brzeg żółtego pola, żeby zmienić czas. Kliknij pole, żeby zmienić głośność. Prawy przycisk: usuń.": "Drag an edge of the yellow area to change the time. Click the area to change the volume. Right-click: delete.",
  "Wyciszenie kawałka: kliknij początek i koniec albo przeciągnij w bok": "Mute a part: click its start and end, or drag sideways",
  "Rozmycia": "Blurs",
  "Zaznacz, co rozmyć.": "Select what to blur.",
  "Cały obraz": "Full picture",
  "9:16 TikTok": "9:16 TikTok",
  "Ściszanie fragmentu": "Make a part quieter",
  "Głośność fragmentu": "Volume of this part",
  "Zastosuj": "Apply",
  "Na wszystkich ścieżkach": "On all tracks",
  "Usuń ściszenie": "Remove",
  "0% · cisza": "0% · silent",
  "Cisza": "Silent",
  "Wszystkie ścieżki": "All tracks",
  "Zapisz z rozmyciem": "Save with blur",
  "Zapisz ze ściszeniem": "Save with quieter parts",
  "Nie znam rozmiaru obrazu tego klipu — rozmycie niedostępne": "The picture size of this clip is unknown — blur is not available",
  "Przeciągnij w górę lub w dół: głośność · w bok: zaznacz fragment do ściszenia": "Drag up or down: volume · sideways: select a part to make quieter",
  "Bez tego cięcie jest natychmiastowe, ale zaczyna się od najbliższej klatki kluczowej (do 1 s wcześniej)": "Without it the cut is instant, but starts at the nearest keyframe (up to 1 s earlier)",
  "Dokładne cięcie": "Exact cut",
  "Wyłączone: nowa wersja zastępuje oryginał, a oryginał trafia do Kosza": "Off: the new version replaces the original, and the original goes to the Recycle Bin",
  "Zachowaj oryginał": "Keep the original",
  "Przeciągnij do Discorda, Eksploratora lub przeglądarki": "Drag into Discord, Explorer or a browser",
  "Otwórz": "Open",
  "Potem Ctrl+V w Discordzie": "Then Ctrl+V in Discord",
  "Kopiuj": "Copy",
  "Pokaż w folderze": "Show in folder",
  "Język": "Language",
  "Język okna, dymków i menu przy zegarze.": "Language of the window, notifications and tray menu.",
  "Jak Windows": "Same as Windows",
  "Język / Language": "Language",
  "Nie nagrywa": "Not recording",
  "Wznawiam…": "Resuming…",
  "za mało pamięci w komputerze — czekam, aż się zwolni": "the computer is out of memory — waiting for it to free up",
  "w komputerze skończyła się pamięć (RAM), zamknij jakiś duży program": "the computer ran out of memory (RAM), close a big program",
  "W komputerze skończyła się pamięć (RAM), zamknij jakiś duży program": "The computer ran out of memory (RAM), close a big program",
  "Przełączam…": "Switching…",
  "Wstrzymane": "Paused",
  "Nagrywa pulpit": "Recording the desktop",
  "Nagrywa": "Recording",
  "Clipeon ma problem": "Clipeon has a problem",
  "Clipeon wznawia nagrywanie": "Clipeon is resuming recording",
  "Wznów": "Resume",
  "Wstrzymaj": "Pause",
  "Składam nagranie w jeden plik": "Joining the recording into one file",
  "Zapisuję film": "Saving the film",
  "Zakończ film": "End film",
  "Nagraj film": "Record film",
  "Zapisuję film…": "Saving the film…",
  "Film zapisany": "Film saved",
  "Film zmniejszony": "Film shrunk",
  "Desktop Duplication przez RAM": "Desktop Duplication via RAM",
  "Ekran": "Screen",
  "Automatycznie": "Automatic",
  "Który ekran nagrywać": "Which screen to record",
  "Którą grę nagrywać": "Which game to record",
  "Nagrywa cały czas, nazwę bierze z okna na wierzchu": "Records all the time, takes the name from the window on top",
  "Nie znaleziono monitorów": "No monitors found",
  "Skopiowano diagnostykę — wklej ją do zgłoszenia": "Diagnostics copied — paste them into the report",
  "Uruchamiam nagrywanie od nowa…": "Restarting recording…",
  "Zapisuję klip…": "Saving the clip…",
  "Kliknij „Nagraj film”, aby nagrywać bez przerwy, aż klikniesz jeszcze raz.": "Click “Record film” to record non-stop until you click again.",
  "Usuń zaznaczone": "Delete selected",
  "Przeniesiono do Kosza": "Moved to the Recycle Bin",
  "Styczeń": "January",
  "Luty": "February",
  "Marzec": "March",
  "Kwiecień": "April",
  "Maj": "May",
  "Czerwiec": "June",
  "Lipiec": "July",
  "Sierpień": "August",
  "Wrzesień": "September",
  "Październik": "October",
  "Listopad": "November",
  "Grudzień": "December",
  "Dzisiaj": "Today",
  "Wczoraj": "Yesterday",
  "Wcześniej w tym miesiącu": "Earlier this month",
  "Plik gotowy — przeciągnij jeszcze raz": "File ready — drag again",
  "Poczekaj, aż skończy się zapisywanie": "Wait until saving finishes",
  "Ten klip nie odtwarza się w podglądzie (HEVC wymaga rozszerzenia HEVC z Microsoft Store). Przycinanie i kompresja nadal działają.": "This clip does not play in the preview (HEVC needs the HEVC extension from the Microsoft Store). Trimming and compression still work.",
  "Pełny ekran jest niedostępny": "Full screen is not available",
  "Wyjdź z pełnego ekranu (F)": "Exit full screen (F)",
  "Odtwórz (spacja)": "Play (space)",
  "Pauza (spacja)": "Pause (space)",
  "Ten ffmpeg nie umie zapisać WebP": "This ffmpeg cannot write WebP",
  "Bez limitu": "No limit",
  "Bez zmian": "No change",
  "Do 10 MB (Discord)": "Up to 10 MB (Discord)",
  "Zapisz wykadrowany": "Save cropped",
  "Zapisz przycięty": "Save trimmed",
  "Zapisz z nową głośnością": "Save with new volume",
  "Zmień coś w klipie, żeby zapisać nową wersję.": "Change something in the clip to save a new version.",
  "Nowa wersja zastąpi oryginał (oryginał trafi do Kosza).": "The new version will replace the original (the original goes to the Recycle Bin).",
  "Mikrofon": "Microphone",
  "Discord i reszta": "Discord and the rest",
  "mojego głosu": "my voice",
  "Discorda i reszty": "Discord and the rest",
  "dźwięku gry": "game audio",
  "Dalej nie ma znaczników": "No more markers",
  "Ten film nie ma znaczników": "This film has no markers",
  "Nie znam rozmiaru obrazu tego klipu — kadrowanie niedostępne": "Unknown picture size of this clip — cropping unavailable",
  "Mierzę…": "Measuring…",
  "Przygotowuję plik…": "Preparing the file…",
  "Zapisuję…": "Saving…",
  "Zapisano. Oryginał jest w Koszu": "Saved. The original is in the Recycle Bin",
  "Rozmiar": "Size",
  "Opcje": "Options",
  "Brak": "None",
  "Cofnij zmiany": "Undo changes",
  "Niezapisane zmiany": "Unsaved changes",
  "Wszystkie": "All",
  "Inne": "Other",
  "Filtruj według gry": "Filter by game",
  "Edytor pamięta Twoje zmiany tego klipu — otwórz go, żeby je zapisać albo cofnąć": "The editor remembers your changes to this clip — open it to save or undo them",
  "Początek zaznaczenia w miejscu odtwarzania": "Start the selection at the playhead",
  "Koniec zaznaczenia w miejscu odtwarzania": "End the selection at the playhead",
  "Przywraca cały klip, głośność 100%, bez kadru, MP4 bez zmiany rozmiaru": "Back to the whole clip, 100% volume, no crop, MP4 at the original size",
  "Przygotowuję plik do przeciągnięcia…": "Preparing the file for dragging…",
  "Skopiowano — wklej Ctrl+V w Discordzie": "Copied — paste with Ctrl+V in Discord",
  "Klip przeniesiony do Kosza": "Clip moved to the Recycle Bin",
  "Poczekaj, aż skończy się poprzedni zapis": "Wait until the previous save finishes",
  "Przytnij…": "Trim…",
  "Wróć do edycji": "Back to editing",
  "Zapisano": "Saved",
  "Kopiuj (wklej Ctrl+V w Discordzie)": "Copy (paste with Ctrl+V in Discord)",
  "Usuń": "Delete",
  "Lekka": "Light",
  "Standard": "Standard",
  "Najwyższa": "Highest",
  "Płynna": "Smooth",
  "Własne": "Custom",
  "Własne klatki/s i Mb/s — zmienisz je po włączeniu „Dla nerdów”": "Custom fps and Mb/s — change them after turning on “For nerds”",
  "Oryginał": "Original",
  "Mniejszy": "Smaller",
  "HEVC · ok. ½": "HEVC · about ½",
  "Najmniejszy": "Smallest",
  "AV1 · ok. ⅓": "AV1 · about ⅓",
  "Domyślny systemowy": "System default",
  "Wybrany mikrofon (niepodłączony)": "Selected microphone (disconnected)",
  "Główny monitor": "Main monitor",
  "Wybrany format (ta karta go nie zapisuje)": "Selected format (this card can't write it)",
  "Mikrofon jest wyłączony. Wybranie urządzenia go włączy.": "The microphone is off. Picking a device turns it on.",
  "Podgląd w Clipeonie wymaga rozszerzenia HEVC z Microsoft Store, a Discord w przeglądarce może takiego klipu nie odtworzyć.": "Preview in Clipeon needs the HEVC extension from the Microsoft Store, and Discord in a browser may not play such a clip.",
  "Karty Radeon RX 7000 zapisują ten format w 1920×1082 — na dole klipu są 2 czarne linie.": "Radeon RX 7000 cards write this format at 1920×1082 — there are 2 black lines at the bottom of the clip.",
  "Ten monitor ma włączony HDR. Klipy zapisują się w zwykłych kolorach (SDR), więc mogą wyglądać na bledsze niż w grze.": "This monitor has HDR on. Clips are saved in normal colours (SDR), so they may look paler than in the game.",
  "Film ma jakość trybu, który akurat nagrywa. Teraz:": "A film has the quality of the mode that is recording. Now:",
  "Gra: klatki/s": "Game: fps",
  "Gra: Mb/s": "Game: Mb/s",
  "Pulpit: klatki/s": "Desktop: fps",
  "Pulpit: Mb/s": "Desktop: Mb/s",
  "Ikona przy zegarze": "Icon next to the clock",
  "Sprawdzanie nowej wersji": "Checking for new versions",
  "Napis z cząsteczek": "Particle title",
  "Usuwanie starych klipów": "Deleting old clips",
  "Limit miejsca na klipy": "Space limit for clips",
  "Uruchamianie razem z Windows": "Start with Windows",
  "Zapisano. Nagrywanie wystartowało z nowymi ustawieniami.": "Saved. Recording restarted with the new settings.",
  "Zapisano. Nowe ustawienia działają.": "Saved. The new settings are active.",
  "Naciśnij skrót…": "Press a shortcut…",
  "Folder": "Folder",
  "Kopiuj plik klipu (Ctrl+C) — potem Ctrl+V w Discordzie": "Copy the clip file (Ctrl+C) — then Ctrl+V in Discord",
  "Pobierz i zainstaluj nową wersję. Clipeon uruchomi się ponownie sam.": "Download and install the new version. Clipeon restarts by itself.",
  "Instalowanie… Clipeon uruchomi się ponownie": "Installing… Clipeon will restart",
  "Sprawdzam…": "Checking…",
  "Masz najnowszą wersję.": "You have the latest version.",
  "Klip zapisany": "Clip saved",
  "Zaznacz": "Select",
  "Nagrane w trybie pulpitu": "Recorded in desktop mode",
  " · HDR": " · HDR",
  "H.264 — karta AMD (działa wszędzie)": "H.264 — AMD card (plays everywhere)",
  "H.264 — karta NVIDIA (działa wszędzie)": "H.264 — NVIDIA card (plays everywhere)",
  "H.264 — grafika Intel (działa wszędzie)": "H.264 — Intel graphics (plays everywhere)",
  "HEVC — karta AMD (mniejsze pliki)": "HEVC — AMD card (smaller files)",
  "HEVC — karta NVIDIA (mniejsze pliki)": "HEVC — NVIDIA card (smaller files)",
  "HEVC — grafika Intel (mniejsze pliki)": "HEVC — Intel graphics (smaller files)",
  "AV1 — karta AMD (najmniejsze pliki)": "AV1 — AMD card (smallest files)",
  "AV1 — karta NVIDIA (najmniejsze pliki)": "AV1 — NVIDIA card (smallest files)",
  "AV1 — grafika Intel (najmniejsze pliki)": "AV1 — Intel graphics (smallest files)",
  "H.264 — Mac (działa wszędzie)": "H.264 — Mac (plays everywhere)",
  "HEVC — Mac (mniejsze pliki)": "HEVC — Mac (smaller files)",
  "H.264 — karta przez Windows (starszy sterownik)": "H.264 — card through Windows (older driver)",
  "H.264 — procesor (wolniejsze, gdy karta nie działa)": "H.264 — processor (slower, when the card doesn't work)",
  "Pełna jakość — bez zmian (największy plik)": "Full quality — unchanged (largest file)",
  "Mniejszy plik — HEVC, ok. połowa rozmiaru": "Smaller file — HEVC, about half the size",
  "Najmniejszy plik — AV1, ok. 1/3 rozmiaru": "Smallest file — AV1, about 1/3 of the size",
  "Pokaż dziennik zdarzeń": "Show event log",
  "Sprawdź aktualizacje": "Check for updates",
  "Wstrzymaj nagrywanie": "Pause recording",
  "Wznów nagrywanie": "Resume recording",
  "Tryb: Gra": "Mode: Game",
  "Tryb: Pulpit": "Mode: Desktop",
  "Otwórz folder klipów": "Open clips folder",
  "Biblioteka…": "Library…",
  "Ustawienia…": "Settings…",
  "Zakończ": "Quit",
  "○ Uruchamiam nagrywanie…": "○ Starting recording…",
  "Nie udało się zapisać klipu": "Couldn't save the clip",
  "Clipeon nie nagrywa": "Clipeon is not recording",
  "Problem z mikrofonem": "Microphone problem",
  "Nagranie jest czarne": "The recording is black",
  "Od 10 s Clipeon nagrywa sam czarny obraz. Jeśli na ekranie coś widać, Windows nie oddaje obrazu — za chwilę Clipeon uruchomi nagrywanie od nowa, a potem spróbuje innej metody. Klipy z tego czasu mogą być czarne.": "For 10 s Clipeon has been recording only a black picture. If something is on your screen, Windows isn't handing over the picture — Clipeon will soon restart recording and then try another method. Clips from this time may be black.",
  "Obraz znów się nagrywa": "The picture is recording again",
  "Na nagrywanym ekranie znów coś widać": "Something is visible on the recorded screen again",
  "Nagrywanie znów działa": "Recording works again",
  "Clipeon sam wznowił nagrywanie": "Clipeon resumed recording by itself",
  "Nagrywam film": "Recording a film",
  "Film zakończony": "Film ended",
  "Koniec filmu": "End of film",
  "Zapisuję plik…": "Saving the file…",
  "Nie nagrywasz filmu": "You are not recording a film",
  "Film został w pełnej jakości": "The film stayed in full quality",
  "Nie udało się nagrać filmu": "Couldn't record the film",
  "Nagrywanie działa wolniej": "Recording runs slower",
  "Zakończysz go w oknie Clipeona albo w menu przy zegarze": "End it in the Clipeon window or in the menu next to the clock",
  "Znaczniki działają w trakcie filmu — zacznij go w oknie Clipeona": "Markers work during a film — start one in the Clipeon window",
  "Schowek jest zajęty przez inny program — spróbuj jeszcze raz": "The clipboard is busy in another program — try again",
  "Nic do zrobienia — przytnij klip, wybierz rozmiar albo zmień głośność": "Nothing to do — trim the clip, pick a size or change the volume",
  "Zaznaczony fragment jest za krótki (minimum 0,5 s)": "The selected part is too short (at least 0.5 s)",
  "części": "parts",
  "film": "film",
  "Nagrywanie wstrzymane": "Recording paused",
  "Aktualizuj": "Update",
  "Aktualizacja zajmie kilka sekund": "It only takes a few seconds",
  "Aktualizacja się nie udała": "The update failed",
  "Pobieranie aktualizacji…": "Downloading the update…",
  "Wybrana gra": "Selected game",
  "Nagrywaj tylko grę": "Record only the game",
  "Po Alt+Tab obraz zatrzymuje się na ostatniej klatce gry, więc Discord ani przeglądarka nie trafią do klipu. Dźwięk nagrywa się dalej.": "After Alt+Tab the picture freezes on the last game frame, so Discord or your browser never end up in a clip. Sound keeps recording.",
  "Zapisz klip": "Save clip",
  "Znacznik w filmie": "Film marker",
  "Skróty": "Shortcuts",
  "Zapisz klip głosem": "Save a clip by voice",
  "eksperyment": "may explode",
  "Bardzo wadliwe — to bardziej żart niż prawdziwa funkcja.": "Very buggy — more of a joke than a real feature.",
  "Troll opcja (most likely will explode or something). Jest dla beki i nie działa poprawnie: potrafi zapisać klip, gdy nic nie mówisz, albo nie zareagować na frazę.": "Troll option (most likely will explode or something). It's just for fun and doesn't work properly: it can save a clip when you say nothing, or ignore your phrase.",
  "Powiedz swoją frazę, np. „record video”, a Clipeon zapisze klip. Uczy się Twojego głosu na tym komputerze — bez internetu i bez konta.": "Say your phrase, e.g. “record video”, and Clipeon saves a clip. It learns your voice on this computer — no internet, no account.",
  "Twoja fraza": "Your phrase",
  "Naucz frazy": "Teach phrase",
  "Naucz od nowa": "Teach again",
  "Zapomnij frazę": "Forget phrase",
  "Czułość komendy głosowej": "Voice command sensitivity",
  "Gdy klip zapisuje się sam, choć nic nie mówisz — mniej. Gdy Clipeon nie reaguje na frazę — więcej.": "If clips save on their own when you didn't say it — lower. If Clipeon ignores your phrase — higher.",
  "Mniej pomyłek": "Fewer mistakes",
  "Zwykła": "Normal",
  "Łatwiej rozpoznaje": "Recognizes more easily",
  "Nauczona. Powiedz ją w grze, a Clipeon zapisze klip. Możesz też nauczyć go nowej.": "Learned. Say it in game and Clipeon saves a clip. You can also teach a new one.",
  "Kliknij „Naucz frazy” i powiedz ją 3 razy, z krótką przerwą przed i po.": "Click “Teach phrase” and say it 3 times, with a short pause before and after.",
  "Działa tylko, gdy nagrywa się „Mój mikrofon” (Ustawienia → Dźwięk).": "Works only while “My microphone” is being recorded (Settings → Audio).",
  "Najpierw naucz Clipeona swojej frazy — przycisk poniżej.": "First teach Clipeon your phrase — button below.",
  "Gotowe! Powiedz frazę w grze, a Clipeon zapisze klip.": "Done! Say the phrase in game and Clipeon saves a clip.",
  "Gotowe! Zapisz zmiany, żeby włączyć zapisywanie klipu głosem.": "Done! Save changes to turn on saving clips by voice.",
  "Rozpoznawanie mowy nie działa": "Voice recognition is not working",
  "Mikrofon się nie nagrywa. Włącz „Mój mikrofon” i zapisz ustawienia, a potem spróbuj jeszcze raz.": "The microphone isn't being recorded. Turn on “My microphone”, save settings, then try again.",
  "Nic nie usłyszałem. Powiedz frazę wyraźnie, z krótką przerwą przed i po.": "I didn't hear anything. Say the phrase clearly, with a short pause before and after.",
  "Te trzy powtórzenia za bardzo się różnią (może coś przerwało). Spróbuj jeszcze raz, w ciszy.": "These three takes differ too much (maybe something interrupted). Try again somewhere quiet."
 },
 "wzory": [
  ["^Ostatnie (.+) z bufora przepadnie\\. Zapisz je jako klip, jeśli chcesz je zachować\\.$", "The last $1 in the buffer will be lost. Save them as a clip if you want to keep them."],
  ["^\\+ 1 gra$", "+ 1 game"],
  ["^\\+ (\\d+) gr(?:y|ier)$", "+ $1 games"],
  ["^Nie udało się zapisać gwiazdki: (.+)$", "Couldn't save the star: $1"],
  ["^z (.+) s$", "of $1 s"],
  ["^Rozmycie (\\d+)$", "Blur $1"],
  ["^Rozmycie · (.+)$", "Blur · $1"],
  ["^Usuń: (.+)$", "Remove: $1"],
  ["^(.+): (\\d+)% od (.+) do (.+) — kliknij, żeby zmienić$", "$1: $2% from $3 to $4 — click to change"],
  ["^(.+) · (\\d+:\\d\\d,\\d – \\d+:\\d\\d,\\d \\(.+ s\\))$", "$1 · $2"],
  [
   "^Pulpit · (.+)$",
   "Desktop · $1"
  ],
  [
   "^Niezapisane zmiany · (\\d+) s$",
   "Unsaved changes · $1 s"
  ],
  [
   "^Powiedz teraz swoją frazę \\((\\d) z 3\\)…$",
   "Say your phrase now ($1 of 3)…"
  ],
  [
   "^Nie nagrywa: (.+) — ponawiam…$",
   "Not recording: $1 — retrying…"
  ],
  [
   "^Nie udało się uruchomić nagrywania: (.+)$",
   "Couldn't start recording: $1"
  ],
  [
   "^Nie udało się uruchomić ffmpeg: (.+)$",
   "Couldn't start ffmpeg: $1"
  ],
  [
   "^nie udało się uruchomić ffmpeg: (.+)$",
   "couldn't start ffmpeg: $1"
  ],
  [
   "^Nie udało się uruchomić zapisu filmu: (.+)$",
   "Couldn't start saving the film: $1"
  ],
  [
   "^Nie udało się uruchomić strażnika: (.+)$",
   "Couldn't start the watchdog: $1"
  ],
  [
   "^Nie można nagrywać \\((.+?)\\): (.+)$",
   "Can't record ($1): $2"
  ],
  [
   "^Skrót (.+?) jest zajęty przez inny program \\((.+)\\)$",
   "Shortcut $1 is taken by another program ($2)"
  ],
  [
   "^Błąd w (.+?): (.+)$",
   "Error in $1: $2"
  ],
  [
   "^Błąd przesyłania do ffmpeg: (.+)$",
   "Error sending data to ffmpeg: $1"
  ],
  [
   "^Wideo: ffmpeg przestał działać: (.+)$",
   "Video: ffmpeg stopped working: $1"
  ],
  [
   "^enkoder wideo przestał działać \\((.+)\\)$",
   "the video encoder stopped working ($1)"
  ],
  [
   "^enkoder dźwięku \\(ffmpeg\\) przestał działać: (.+)$",
   "the audio encoder (ffmpeg) stopped working: $1"
  ],
  [
   "^Enkoder (.+?) nie działa: (.+)$",
   "Encoder $1 doesn't work: $2"
  ],
  [
   "^chwilowa utrata obrazu z ekranu \\(próba (.+?) z karty (.+) się nie udała\\)$",
   "the screen picture was lost for a moment (attempt $1 on card $2 failed)"
  ],
  [
   "^rozdzielczość ekranu zmieniła się na (.+)$",
   "the screen resolution changed to $1"
  ],
  [
   "^nie ma ekranu (.+) na żadnej karcie$",
   "screen $1 isn't on any graphics card"
  ],
  [
   "^ffmpeg zakończył się błędem: (.+)$",
   "ffmpeg ended with an error: $1"
  ],
  [
   "^ffmpeg nie złożył filmu: (.+)$",
   "ffmpeg didn't put the film together: $1"
  ],
  [
   "^nie udało się zapisać filmu na dysk \\((.+)\\)$",
   "couldn't save the film to disk ($1)"
  ],
  [
   "^wątek przechwytywania: (.+)$",
   "capture thread: $1"
  ],
  [
   "^nieobsługiwany format obrazu ekranu \\((.+)\\)$",
   "unsupported screen picture format ($1)"
  ],
  [
   "^nieobsługiwany format miksera: (.+) bitów$",
   "unsupported mixer format: $1 bits"
  ],
  [
   "^Za mało miejsca na dysku z folderem (.+) — zwolnij miejsce$",
   "Not enough space on the drive with $1 — free up some space"
  ],
  [
   "^Nie udało się zapisać klipu: (.+)$",
   "Couldn't save the clip: $1"
  ],
  [
   "^Nie udało się zapisać filmu: (.+)$",
   "Couldn't save the film: $1"
  ],
  [
   "^Nie udało się zacząć filmu: (.+)$",
   "Couldn't start the film: $1"
  ],
  [
   "^Nie udało się zmniejszyć filmu: (.+)$",
   "Couldn't shrink the film: $1"
  ],
  [
   "^Nie udało się go zmniejszyć: (.+)$",
   "Couldn't shrink it: $1"
  ],
  [
   "^Film został w pełnej jakości: (.+)$",
   "The film stayed in full quality: $1"
  ],
  [
   "^Nie udało się nadać nazwy klipowi: (.+)$",
   "Couldn't name the clip: $1"
  ],
  [
   "^Nie udało się nadać nazwy filmowi: (.+)$",
   "Couldn't name the film: $1"
  ],
  [
   "^Nie udało się odzyskać filmu z (.+?): (.+)$",
   "Couldn't recover the film from $1: $2"
  ],
  [
   "^Nie udało się złożyć filmu z (.+?): (.+)$",
   "Couldn't put the film together from $1: $2"
  ],
  [
   "^Odzyskuję film przerwany awarią: (.+)$",
   "Recovering a film cut short by a crash: $1"
  ],
  [
   "^Nagrywanie jest wstrzymane — wznów je, żeby (.+)$",
   "Recording is paused — resume it to $1"
  ],
  [
   "^Znaczniki działają w trakcie filmu — zacznij go skrótem (.+)$",
   "Markers work while a film is recording — start one with $1"
  ],
  [
   "^Wybrany mikrofon jest odłączony — Clipeon nagrywa z „(.+)”\\. Wróci na wybrany, gdy tylko się pojawi\\.$",
   "The selected microphone is disconnected — Clipeon is recording from “$1”. It switches back as soon as it reappears."
  ],
  [
   "^Wybrany odłączony, nagrywam z „(.+)”$",
   "Selected one disconnected, recording from “$1”"
  ],
  [
   "^Ekran (.+) jest za duży dla H\\.264 na tej karcie — Clipeon nagrywa go w HEVC\\.$",
   "Screen $1 is too large for H.264 on this card — Clipeon records it in HEVC."
  ],
  [
   "^Ekran (.+?) jest za duży dla enkodera — Clipeon nagrywa go zmniejszony do (.+)\\.$",
   "Screen $1 is too large for the encoder — Clipeon records it scaled down to $2."
  ],
  [
   "^Klip jest za długi, żeby zmieścić go w (.+) MB — przytnij go najpierw$",
   "The clip is too long to fit in $1 MB — trim it first"
  ],
  [
   "^Nie udało się zmieścić klipu w (.+) MB — przytnij go$",
   "Couldn't fit the clip in $1 MB — trim it"
  ],
  [
   "^(.+?) może mieć najwyżej (.+) s — przytnij klip$",
   "$1 can be at most $2 s — trim the clip"
  ],
  [
   "^Ustawienia zapisane, ale nie udało się zmienić autostartu: (.+)$",
   "Settings saved, but autostart couldn't be changed: $1"
  ],
  [
   "^Nie udało się skopiować klipu: (.+)$",
   "Couldn't copy the clip: $1"
  ],
  [
   "^Nie udało się przenieść klipu do Kosza: (.+)$",
   "Couldn't move the clip to the Recycle Bin: $1"
  ],
  [
   "^Nie udało się rozpocząć przeciągania: (.+)$",
   "Couldn't start dragging: $1"
  ],
  [
   "^Nie udało się pobrać aktualizacji: (.+)$",
   "Couldn't download the update: $1"
  ],
  [
   "^Nie udało się sprawdzić aktualizacji: (.+)$",
   "Couldn't check for updates: $1"
  ],
  [
   "^Nie udało się zainstalować aktualizacji: (.+)$",
   "Couldn't install the update: $1"
  ],
  [
   "^Nie udało się odczytać listy mikrofonów: (.+)$",
   "Couldn't read the list of microphones: $1"
  ],
  [
   "^Nie udało się zapisać wyniku: (.+)$",
   "Couldn't save the result: $1"
  ],
  [
   "^Nie udało się zastąpić oryginału \\(plik jest otwarty w innym programie\\?\\): (.+)$",
   "Couldn't replace the original (is the file open in another program?): $1"
  ],
  [
   "^Nie udało się zastąpić oryginału: (.+)$",
   "Couldn't replace the original: $1"
  ],
  [
   "^Oryginał zostaje jako (.+?): (.+)$",
   "The original stays as $1: $2"
  ],
  [
   "^Nie mogę odczytać miniatury: (.+)$",
   "Can't read the thumbnail: $1"
  ],
  [
   "^Nie mogę zapisać pliku filmu: (.+)$",
   "Can't save the film file: $1"
  ],
  [
   "^Nie mogę zapisać pliku tymczasowego: (.+)$",
   "Can't save the temporary file: $1"
  ],
  [
   "^Nie mogę zapisać znaczników filmu: (.+)$",
   "Can't save the film markers: $1"
  ],
  [
   "^Nie mogę zapisać listy części filmu: (.+)$",
   "Can't save the list of film parts: $1"
  ],
  [
   "^Nie mogę utworzyć folderu configu: (.+)$",
   "Can't create the settings folder: $1"
  ],
  [
   "^Nie mogę utworzyć folderu na plik do przeciągnięcia: (.+)$",
   "Can't create the folder for the drag file: $1"
  ],
  [
   "^Nie mogę zapisać w (.+?): (.+)$",
   "Can't save in $1: $2"
  ],
  [
   "^Nie mogę odczytać (.+?): (.+)$",
   "Can't read $1: $2"
  ],
  [
   "^Nie mogę utworzyć (.+?): (.+)$",
   "Can't create $1: $2"
  ],
  [
   "^Nie mogę zapisać (.+?): (.+)$",
   "Can't save $1: $2"
  ],
  [
   "^Ten Windows nie obsługuje: (.+) — używam ustawień domyślnych$",
   "This Windows doesn't support: $1 — using default settings"
  ],
  [
   "^Powód: (.+)\\. Zapisuję plik…$",
   "Reason: $1. Saving the file…"
  ],
  [
   "^(.+) kończy nagrywanie$",
   "$1 ends the recording"
  ],
  [
   "^Dostępna aktualizacja (.+)$",
   "Update $1 available"
  ],
  [
   "^Wybrana gra \\((.+)\\) się zamknęła — czekam na nią$",
   "The selected game ($1) closed — waiting for it"
  ],
  [
   "^Wybrana gra \\((.+)\\) wystartowała — zaczynam nagrywać$",
   "The selected game ($1) started — recording"
  ],
  [
   "^Czekam na (.+)$",
   "Waiting for $1"
  ],
  [
   "^Nagrywa: (.+)$",
   "Recording: $1"
  ],
  [
   "^Wznawiam nagrywanie: (.+)$",
   "Resuming recording: $1"
  ],
  [
   "^(.*?)(\\d+) kl\\./s(.*)$",
   "$1$2 fps$3"
  ],
  [
   "^Windows zmienił urządzenie dźwięku \\(np\\. po zamknięciu gry\\)\\. Clipeon przełącza na nowe: (.+)\\. Obraz nagrywa się dalej\\.$",
   "Windows changed the audio device (e.g. after closing a game). Clipeon is switching to the new one: $1. The picture keeps recording."
  ],
  [
   "^Zakończ film i zapisz go(.*)$",
   "End the film and save it$1"
  ],
  [
   "^Nagraj film: nagrywa bez przerwy, aż klikniesz jeszcze raz(.*)\\. Klipy działają w tym czasie jak zwykle\\.$",
   "Record film: records non-stop until you click again$1. Clips work as usual meanwhile."
  ],
  [
   "^Zmniejszam ostatni film: (\\d+)%\\. Do końca jest w bibliotece w pełnej jakości\\.$",
   "Shrinking the last film: $1%. Until it's done it is in the library in full quality."
  ],
  [
   "^Teraz: (.+)\\. Ten sposób pokazuje na tym Windows ramkę wokół nagrywanego obrazu; Clipeon wróci do Desktop Duplication, gdy tylko znów zadziała\\.$",
   "Now: $1. On this Windows this method shows a border around the recorded picture; Clipeon goes back to Desktop Duplication as soon as it works again."
  ],
  [
   "^Teraz: (.+)\\.$",
   "Now: $1."
  ],
  [
   "^Nagrywany ekran: (.+) \\(zmień\\)$",
   "Recorded screen: $1 (change)"
  ],
  [
   "^Nagrywana gra: (.+) \\(zmień\\)$",
   "Recorded game: $1 (change)"
  ],
  [
   "^Nagrywam pulpit(.*)$",
   "Recording the desktop$1"
  ],
  [
   "^Nagrywam grę(.*)$",
   "Recording the game$1"
  ],
  [
   "^Ekran (\\d+) · główny$",
   "Screen $1 · main"
  ],
  [
   "^Ekran (\\d+)$",
   "Screen $1"
  ],
  [
   "^Nagrywa tylko, gdy działa (.+)$",
   "Records only while $1 is running"
  ],
  [
   "^Nie udało się skopiować: (.+)$",
   "Couldn't copy: $1"
  ],
  [
   "^1 (klip|film) · (.+)$",
   "1 $1 · $2"
  ],
  [
   "^(\\d+) klip(?:y|ów) · (.+)$",
   "$1 clips · $2"
  ],
  [
   "^(\\d+) film(?:y|ów) · (.+)$",
   "$1 films · $2"
  ],
  [
   "^1 klip zaznaczony$",
   "1 clip selected"
  ],
  [
   "^1 film zaznaczony$",
   "1 film selected"
  ],
  [
   "^(\\d+) klip(?:y zaznaczone|ów zaznaczonych)$",
   "$1 clips selected"
  ],
  [
   "^(\\d+) film(?:y zaznaczone|ów zaznaczonych)$",
   "$1 films selected"
  ],
  [
   "^1 klip$",
   "1 clip"
  ],
  [
   "^1 film$",
   "1 film"
  ],
  [
   "^(\\d+) klip(?:y|ów)$",
   "$1 clips"
  ],
  [
   "^(\\d+) film(?:y|ów)$",
   "$1 films"
  ],
  [
   "^Naciśnij (.+) w grze, aby zapisać ostatnie (\\d+) s\\.$",
   "Press $1 in game to save the last $2 s."
  ],
  [
   "^Naciśnij (.+) albo kliknij „Nagraj film”, aby nagrywać bez przerwy\\. Ten sam skrót kończy nagranie\\.$",
   "Press $1 or click “Record film” to record non-stop. The same shortcut ends the recording."
  ],
  [
   "^Przenieść do Kosza: (.+)\\?$",
   "Move to the Recycle Bin: $1?"
  ],
  [
   "^Nie udało się usunąć (\\d+) z (\\d+) \\(są w użyciu\\)$",
   "Couldn't delete $1 of $2 (they are in use)"
  ],
  [
   "^(Styczeń|Luty|Marzec|Kwiecień|Maj|Czerwiec|Lipiec|Sierpień|Wrzesień|Październik|Listopad|Grudzień) (\\d{4})$",
   "$1 $2"
  ],
  [
   "^(\\d+) dni temu$",
   "$1 days ago"
  ],
  [
   "^Zaznaczono (.+) s$",
   "Selected $1 s"
  ],
  [
   "^Zapętlony, bez dźwięku, najwyżej (\\d+) s$",
   "Looping, no sound, at most $1 s"
  ],
  [
   "^Plik ma już (.+)$",
   "The file is already $1"
  ],
  [
   "^Zapisz jako (.+)$",
   "Save as $1"
  ],
  [
   "^Zapisz bez (.+)$",
   "Save without $1"
  ],
  [
   "^(\\w+) może mieć najwyżej (\\d+) s — przytnij zaznaczenie$",
   "$1 can be at most $2 s — trim the selection"
  ],
  [
   "^Zapisuję… (\\d+)%$",
   "Saving… $1%"
  ],
  [
   "^Ścieżka (\\d+)$",
   "Track $1"
  ],
  [
   "^Głośność: (.+)$",
   "Volume: $1"
  ],
  [
   "^Włącz: (.+)$",
   "Unmute: $1"
  ],
  [
   "^Wycisz: (.+)$",
   "Mute: $1"
  ],
  [
   "^Znacznik (\\d+) \\((.+)\\)$",
   "Marker $1 ($2)"
  ],
  [
   "^Zaznaczyłem (\\d+) s — przesuń uchwyty, żeby wybrać inny fragment$",
   "Selected $1 s — move the handles to pick another part"
  ],
  [
   "^(.+) · przeciągnij obraz do Discorda, Eksploratora lub przeglądarki$",
   "$1 · drag the picture into Discord, Explorer or a browser"
  ],
  [
   "^Przenieść klip „(.+)” do Kosza\\?$",
   "Move the clip “$1” to the Recycle Bin?"
  ],
  [
   "^Kompresja do (\\d+) MB…(.*)$",
   "Compressing to $1 MB…$2"
  ],
  [
   "^Gotowe: (.+)$",
   "Done: $1"
  ],
  [
   "^Kompresuj do (\\d+) MB$",
   "Compress to $1 MB"
  ],
  [
   "^(\\d+) klatek na sekundę, (\\d+) Mb/s \\(polecane\\)$",
   "$1 frames per second, $2 Mb/s (recommended)"
  ],
  [
   "^(\\d+) klatek na sekundę, (\\d+) Mb/s$",
   "$1 frames per second, $2 Mb/s"
  ],
  [
   "^Domyślny systemowy \\((.+)\\)$",
   "System default ($1)"
  ],
  [
   "^(.+) \\(niepodłączony\\)$",
   "$1 (disconnected)"
  ],
  [
   "^Godzina filmu zajmie ok\\. (.+) zamiast (.+)\\. Podgląd HEVC w Clipeonie wymaga rozszerzenia HEVC z Microsoft Store\\.$",
   "An hour of film takes about $1 instead of $2. HEVC preview in Clipeon needs the HEVC extension from the Microsoft Store."
  ],
  [
   "^Godzina filmu zajmie ok\\. (.+) zamiast (.+)\\. AV1 odtwarza Clipeon, przeglądarki i Discord; starsze programy mogą go nie otworzyć\\.$",
   "An hour of film takes about $1 instead of $2. AV1 plays in Clipeon, browsers and Discord; older programs may not open it."
  ],
  [
   "^Godzina filmu zajmie ok\\. (.+)\\.$",
   "An hour of film takes about $1."
  ],
  [
   "^Zajmuje to ok\\. (.+) pamięci RAM w trybie Gra i (.+) w trybie Pulpit\\.$",
   "This takes about $1 of RAM in Game mode and $2 in Desktop mode."
  ],
  [
   "^Ten ekran odświeża się (\\d+) razy na sekundę, więc nagranie i tak będzie miało najwyżej (\\d+) różnych klatek na sekundę\\.$",
   "This screen refreshes $1 times per second, so the recording will have at most $2 different frames per second anyway."
  ],
  [
   "^Niezapisana zmiana: (.+)$",
   "Unsaved change: $1"
  ],
  [
   "^Niezapisane zmiany: (\\d+)$",
   "Unsaved changes: $1"
  ],
  [
   "^i (\\d+) więcej$",
   "and $1 more"
  ],
  [
   "^(.+) — dodaj Ctrl, Alt lub Shift…$",
   "$1 — add Ctrl, Alt or Shift…"
  ],
  [
   "^(.+) jest już zajęty…$",
   "$1 is already taken…"
  ],
  [
   "^Zapisz (\\d+) s$",
   "Save $1 s"
  ],
  [
   "^Skrót: (.+)$",
   "Shortcut: $1"
  ],
  [
   "^Aktualizuj do (.+)$",
   "Update to $1"
  ],
  [
   "^Dostępna wersja (.+)$",
   "Version $1 available"
  ],
  [
   "^Pobieranie aktualizacji…(.*)$",
   "Downloading the update…$1"
  ],
  [
   "^Automatycznie — teraz: (.+)$",
   "Automatic — now: $1"
  ],
  [
   "^Ostatnie (.+)$",
   "Last $1"
  ],
  [
   "^(.+) godz\\. (.+)$",
   "$1 h $2"
  ]
 ]
};
