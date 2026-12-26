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
  "Nagrywanie pulpitu": "Desktop recording",
  "Łączenie…": "Connecting…",
  "Mikrofon wyłączony": "Mic is off",
  "Spróbuj ponownie": "Try again",
  "Pokaż dziennik": "Show log",
  "Kopiuje dane do zgłoszenia błędu": "Copies info for a bug report",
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
  "Zapisano, nagrywanie od nowa.": "Saved, recording restarted.",
  "Liczby i ustawienia zaawansowane": "Numbers and advanced settings",
  "Dla nerdów": "For nerds",
  "Jakość nagrywania": "Recording quality",
  "Gra i Pulpit mają osobną jakość.": "Game and Desktop have separate quality.",
  "Klipy, gdy u góry wybrane jest „Gra”": "Clips when “Game” is selected at the top",
  "Nagrywa teraz": "Recording now",
  "Gotowe ustawienia gry": "Game presets",
  "Klatki/s gry": "Game fps",
  "Mb/s gry": "Game Mb/s",
  "Ekran gry": "Game screen",
  "Dla 1080p. Przy 1440p i 4K więcej.": "For 1080p. More at 1440p and 4K.",
  "Klipy, gdy u góry wybrany jest „Pulpit”": "Clips when “Desktop” is selected at the top",
  "Gotowe ustawienia pulpitu": "Desktop presets",
  "Klatki/s pulpitu": "Desktop fps",
  "Mb/s pulpitu": "Desktop Mb/s",
  "Ekran pulpitu": "Desktop screen",
  "Długie nagrania przyciskiem „Nagraj film”": "Long recordings with the “Record film” button",
  "Rozmiar pliku": "File size",
  "Rozmiar filmów": "Film size",
  "Po nagraniu film zmniejsza się w tle.": "Films shrink in the background after recording.",
  "Nagrywanie": "Recording",
  "Ile ostatnich sekund zapisywać": "How many last seconds to save",
  "Dźwięk": "Audio",
  "Dźwięk z gry i komputera": "Game and computer audio",
  "Osobna ścieżka.": "Separate track.",
  "Gra osobno od Discorda": "Game separate from Discord",
  "Gra i Discord na osobnych ścieżkach.": "Game and Discord on separate tracks.",
  "Mój mikrofon": "My microphone",
  "Który mikrofon": "Which microphone",
  "Który mikrofon nagrywać": "Which microphone to record",
  "Zapisywanie klipów": "Saving clips",
  "Skrót do zapisania klipu": "Shortcut to save a clip",
  "Wciśnij nowy skrót (Esc anuluje).": "Press a new shortcut (Esc cancels).",
  "Skrót do nagrywania filmu": "Shortcut to record a film",
  "Start i stop filmu. Delete usuwa skrót.": "Start and stop a film. Delete clears the shortcut.",
  "Bez skrótu": "No shortcut",
  "Skrót znacznika w filmie": "Film marker shortcut",
  "Znacznik w filmie. W edytorze: [ i ].": "Marker in a film. In the editor: [ and ].",
  "Gdzie zapisywać klipy": "Where to save clips",
  "Podfoldery z miesiącem, np. 2026-11.": "Monthly subfolders, e.g. 2026-11.",
  "Zmień folder…": "Change folder…",
  "Dźwięk po zapisaniu": "Sound after saving",
  "Bez wychodzenia z gry.": "Without leaving the game.",
  "Powiadomienie w rogu ekranu": "Notification in the screen corner",
  "Usuwaj klipy starsze niż": "Delete clips older than",
  "Stare klipy idą do Kosza.": "Old clips go to the Bin.",
  "Liczba dni": "Number of days",
  "dni": "days",
  "Klipy zajmą najwyżej": "Clips take up at most",
  "Limit w GB": "Limit in GB",
  "System": "System",
  "Uruchamiaj razem z Windows": "Start with Windows",
  "Uruchamiaj razem z macOS": "Start with macOS",
  "Clipeon działa w tle jako ikona na pasku menu u góry ekranu.": "Clipeon runs in the background as an icon in the menu bar at the top of the screen.",
  "Clipeon działa w tle przy zegarze.": "Clipeon runs in the background by the clock.",
  "Ikona zawsze widoczna na pasku zadań": "Icon always visible on the taskbar",
  "Obok zegara, a nie schowana pod strzałką „^”.": "Next to the clock, not hidden under the “^” arrow.",
  "Sprawdzaj, czy jest nowa wersja": "Check for new versions",
  "Raz dziennie pyta GitHuba. Klipy zostają u Ciebie.": "Checks GitHub once a day. Clips stay on your PC.",
  "Animowane tło": "Animated background",
  "Znaki w tle i smuga za myszką.": "Background characters and mouse trail.",
  "Napis „Clipeon” z cząsteczek": "“Clipeon” title made of particles",
  "Napis z kropek w rogu okna.": "Dotted logo in the window corner.",
  "Aktualizacja": "Update",
  "Sprawdź teraz": "Check now",
  "Aktualizuj teraz": "Update now",
  "Zaawansowane": "Advanced",
  "Format wideo": "Video format",
  "Sposób przechwytywania obrazu": "Screen capture method",
  "Zostaw „Automatycznie”.": "Leave on “Automatic”.",
  "Automatycznie (polecane)": "Automatic (recommended)",
  "Desktop Duplication — najlżejszy": "Desktop Duplication — lightest",
  "Desktop Duplication przez RAM — bez ramki, odporny na zmiany ekranu": "Desktop Duplication via RAM — no border, survives screen changes",
  "Tryb zgodności": "Compatibility mode",
  "Podpis Clipeona w pliku": "Clipeon tag in the file",
  "„Clipped with Clipeon” we właściwościach pliku.": "“Clipped with Clipeon” in file properties.",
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
  "Kopiuje dane do zgłoszenia błędu.": "Copies info for a bug report.",
  "· by": "· by",
  "Clipeon jest darmowy. Postaw kawę na Ko-fi.": "Clipeon is free. Buy a coffee on Ko-fi.",
  "Cofnij": "Undo",
  "Zapisz zmiany": "Save changes",
  "Zapisać zmiany?": "Save changes?",
  "Niezapisane zmiany.": "Unsaved changes.",
  "Wróć do ustawień": "Back to settings",
  "Nie zapisuj": "Don't save",
  "Zapisz": "Save",
  "Klik: odtwórz / pauza · Przeciągnij: wrzuć plik": "Click: play / pause · Drag: drop the file",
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
  "Cofa wszystkie zmiany": "Undoes all changes",
  "Cofnij wszystko": "Undo all",
  "Zmień nazwę": "Rename",
  "Taka nazwa już jest": "Name already taken",
  "Pusta nazwa": "Empty name",
  "Zła nazwa": "Invalid name",
  "Jeden krok: Ctrl+Z": "One step: Ctrl+Z",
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
  "Brzeg: czas. Klik: głośność.": "Edge: time. Click: volume.",
  "Brzeg: czas. Klik: głośność. Prawy: usuń.": "Edge: time. Click: volume. Right-click: delete.",
  "Wycisz: klik początek i koniec": "Mute: click start and end",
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
  "Rozmycie niedostępne": "Blur unavailable",
  "Góra/dół: głośność · w bok: ściszenie": "Up/down: volume · sideways: mute part",
  "Wyłączone: szybciej, start do 1 s wcześniej": "Off: faster, may start up to 1 s early",
  "Dokładne cięcie": "Exact cut",
  "Wyłączone: oryginał idzie do Kosza": "Off: the original goes to the Bin",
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
  "Diagnostyka skopiowana": "Diagnostics copied",
  "Uruchamiam nagrywanie od nowa…": "Restarting recording…",
  "Zapisuję klip…": "Saving the clip…",
  "Kliknij „Nagraj film”.": "Click “Record film”.",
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
  "Brak podglądu HEVC (rozszerzenie HEVC z Microsoft Store).": "No HEVC preview (HEVC extension from Microsoft Store).",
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
  "Oryginał pójdzie do Kosza.": "The original goes to the Bin.",
  "Mikrofon": "Microphone",
  "Discord i reszta": "Discord and the rest",
  "mojego głosu": "my voice",
  "Discorda i reszty": "Discord and the rest",
  "dźwięku gry": "game audio",
  "Dalej nie ma znaczników": "No more markers",
  "Ten film nie ma znaczników": "This film has no markers",
  "Kadrowanie niedostępne": "Cropping unavailable",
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
  "Początek zaznaczenia w miejscu odtwarzania": "Start the selection at the playhead",
  "Koniec zaznaczenia w miejscu odtwarzania": "End the selection at the playhead",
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
  "Własne ustawienia (Dla nerdów)": "Custom settings (For nerds)",
  "Oryginał": "Original",
  "Mniejszy": "Smaller",
  "HEVC · ok. ½": "HEVC · about ½",
  "Najmniejszy": "Smallest",
  "AV1 · ok. ⅓": "AV1 · about ⅓",
  "Domyślny systemowy": "System default",
  "Wybrany mikrofon (niepodłączony)": "Selected microphone (disconnected)",
  "Główny monitor": "Main monitor",
  "Wybrany format (ta karta go nie zapisuje)": "Selected format (this card can't write it)",
  "Mikrofon wyłączony.": "Mic is off.",
  "Podgląd wymaga rozszerzenia HEVC. Discord w przeglądarce może nie odtworzyć.": "Preview needs the HEVC extension. Discord in a browser may not play it.",
  "Radeon RX 7000: 2 czarne linie na dole.": "Radeon RX 7000: 2 black lines at the bottom.",
  "HDR włączony. Klipy są w SDR.": "HDR is on. Clips are SDR.",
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
  "Zapisano.": "Saved.",
  "Zapisano. Nowe ustawienia działają.": "Saved. The new settings are active.",
  "Naciśnij skrót…": "Press a shortcut…",
  "Folder": "Folder",
  "Kopiuj plik (Ctrl+C)": "Copy file (Ctrl+C)",
  "Zainstaluj nową wersję": "Install the new version",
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
  "H.264 — procesor": "H.264 — CPU",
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
  "Od 10 s nagrywa się czarny obraz. Zaraz restart.": "Recording black for 10 s. Restarting soon.",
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
  "Stop w oknie albo przy zegarze": "Stop in the window or by the clock",
  "Znaczniki działają w trakcie filmu — zacznij go w oknie Clipeona": "Markers work during a film — start one in the Clipeon window",
  "Schowek zajęty, spróbuj jeszcze raz": "Clipboard busy, try again",
  "Brak zmian": "No changes",
  "Zaznaczony fragment jest za krótki (minimum 0,5 s)": "The selected part is too short (at least 0.5 s)",
  "części": "parts",
  "film": "film",
  "Nagrywanie wstrzymane": "Recording paused",
  "Aktualizuj": "Update",
  "Aktualizacja się nie udała": "The update failed",
  "Pobieranie aktualizacji…": "Downloading the update…",
  "Wybrana gra": "Selected game",
  "Nagrywaj tylko grę": "Record only the game",
  "Po Alt+Tab obraz stoi na ostatniej klatce gry.": "After Alt+Tab the picture freezes on the last game frame.",
  "Zapisz klip": "Save clip",
  "Znacznik w filmie": "Film marker",
  "Skróty": "Shortcuts",
  "Zapisz klip głosem": "Save a clip by voice",
  "eksperyment": "may explode",
  "Wadliwe.": "Buggy.",
  "Troll opcja (most likely will explode or something).": "Troll option (most likely will explode or something).",
  "Powiedz frazę, np. „record video”, i jest klip.": "Say a phrase, e.g. “record video”, to clip.",
  "Twoja fraza": "Your phrase",
  "Naucz frazy": "Teach phrase",
  "Naucz od nowa": "Teach again",
  "Zapomnij frazę": "Forget phrase",
  "Czułość komendy głosowej": "Voice command sensitivity",
  "Klipy same z siebie: mniej. Brak reakcji: więcej.": "Random clips: lower. No reaction: higher.",
  "Mniej pomyłek": "Fewer mistakes",
  "Zwykła": "Normal",
  "Łatwiej rozpoznaje": "Recognizes more easily",
  "Nauczona.": "Learned.",
  "Kliknij „Naucz frazy” i powiedz ją 3 razy.": "Click “Teach phrase” and say it 3 times.",
  "Wymaga „Mój mikrofon”.": "Needs “My microphone”.",
  "Najpierw naucz frazy.": "Teach a phrase first.",
  "Gotowe!": "Done!",
  "Gotowe! Zapisz zmiany.": "Done! Save changes.",
  "Rozpoznawanie mowy nie działa": "Voice recognition is not working",
  "Mikrofon wyłączony. Włącz „Mój mikrofon”.": "Mic is off. Turn on “My microphone”.",
  "Nic nie słychać. Jeszcze raz.": "Heard nothing. Try again.",
  "Powtórzenia za bardzo się różnią. Jeszcze raz.": "Takes differ too much. Try again."
 },
 "wzory": [
  ["^Ostatnie (.+) z bufora przepadnie\\.$", "The last $1 in the buffer will be lost."],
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
   "^Mikrofon odłączony — nagrywam z „(.+)”\\.$",
   "Mic disconnected — recording from “$1”."
  ],
  [
   "^Wybrany odłączony, nagrywam z „(.+)”$",
   "Selected one disconnected, recording from “$1”"
  ],
  [
   "^Ekran (.+) za duży dla H\\.264 — nagrywam w HEVC\\.$",
   "Screen $1 too large for H.264 — recording in HEVC."
  ],
  [
   "^Ekran (.+?) za duży — nagrywam w (.+)\\.$",
   "Screen $1 too large — recording at $2."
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
   "^Nie udało się zmienić nazwy: (.+)$",
   "Couldn't rename: $1"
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
   "^Nie udało się zastąpić oryginału: (.+)$",
   "Couldn't replace the original: $1"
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
   "^Nowe urządzenie dźwięku: (.+)\\.$",
   "New audio device: $1."
  ],
  [
   "^Zakończ film i zapisz go(.*)$",
   "End the film and save it$1"
  ],
  [
   "^Nagraj film(.*)\\.$",
   "Record film$1."
  ],
  [
   "^Zmniejszam film: (\\d+)%$",
   "Shrinking film: $1%"
  ],
  [
   "^Teraz: (.+) \\(z ramką\\)\\.$",
   "Now: $1 (with border)."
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
   "^(.+) albo „Nagraj film”\\.$",
   "$1 or “Record film”."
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
   "^Zaznaczono (\\d+) s$",
   "Selected $1 s"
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
   "^Godzina: ok\\. (.+) zamiast (.+)\\. Podgląd wymaga rozszerzenia HEVC\\.$",
   "One hour: about $1 instead of $2. Preview needs the HEVC extension."
  ],
  [
   "^Godzina: ok\\. (.+) zamiast (.+)\\. Starsze programy mogą nie otworzyć\\.$",
   "One hour: about $1 instead of $2. Older programs may not open it."
  ],
  [
   "^Godzina filmu zajmie ok\\. (.+)\\.$",
   "An hour of film takes about $1."
  ],
  [
   "^RAM: ok\\. (.+) \\(Gra\\), (.+) \\(Pulpit\\)\\.$",
   "RAM: about $1 (Game), $2 (Desktop)."
  ],
  [
   "^Ekran ma (\\d+) Hz, więc najwyżej (\\d+) kl\\./s\\.$",
   "Screen is $1 Hz, so at most $2 fps."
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
