// Rozpoznawanie gry: jaki program jest teraz na wierzchu nagrywanego ekranu i jak się ładnie nazywa.
// Clipeon nagrywa cały monitor, więc nazwa gry służy do pokazania „co nagrywam” i do opcji
// „nagrywaj tylko wtedy, gdy działa ta gra”.
use std::path::Path;
use windows::Win32::Foundation::{HWND, LPARAM, TRUE};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFOEXW, MonitorFromWindow};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, MONITORINFOF_PRIMARY,
};
use windows::core::BOOL;
use windows::core::PCWSTR;

/// Program, który Clipeon uznaje za grę.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Gra {
    /// Ładna nazwa z pliku .exe albo tytuł okna, np. „Cyberpunk 2077”
    pub nazwa: String,
    /// Nazwa pliku programu, np. „Cyberpunk2077.exe” (po niej zapamiętujemy wybór)
    pub proces: String,
    /// Pełna ścieżka pliku .exe (z niej bierzemy ikonę do biblioteki klipów); pusta, gdy nie wiadomo
    #[serde(skip)]
    pub sciezka: String,
}

/// Powłoka Windows i sam Clipeon: na wierzchu, ale to nie „program, który nagrywasz”. Klip z pulpitu
/// z otwartym Eksploratorem czy menu Start nie dostaje nazwy programu.
const POWLOKA: &[&str] = &[
    "explorer.exe",
    "searchhost.exe",
    "searchapp.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "applicationframehost.exe",
    "textinputhost.exe",
    "lockapp.exe",
    "clipeon.exe",
    "clipper.exe",
];

/// Programy, które nigdy nie są grą: pulpit, powłoka Windows, przeglądarki, komunikatory, odtwarzacze,
/// launchery gier, nagrywanie i sam Clipeon. Bez wybranej gry ścieżka „Gra” bierze dźwięk ostatniego
/// programu na wierzchu — gdyby był nim Discord, rozmowa trafiłaby do „Gra”, a nie do „Discord i reszta”.
const POMIJANE: &[&str] = &[
    "explorer.exe",
    "searchhost.exe",
    "searchapp.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "applicationframehost.exe",
    "textinputhost.exe",
    "lockapp.exe",
    "taskmgr.exe",
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "opera.exe",
    "opera_gx.exe",
    "brave.exe",
    "vivaldi.exe",
    "iexplore.exe",
    "arc.exe",
    "yandex.exe",
    // Komunikatory
    "discord.exe",
    "discordptb.exe",
    "discordcanary.exe",
    "teamspeak.exe",
    "ts3client_win64.exe",
    "ts3client_win32.exe",
    "skype.exe",
    "slack.exe",
    "ms-teams.exe",
    "teams.exe",
    "telegram.exe",
    "whatsapp.exe",
    "signal.exe",
    "zoom.exe",
    "mumble.exe",
    "guilded.exe",
    "element.exe",
    // Muzyka i filmy
    "spotify.exe",
    "vlc.exe",
    "mpc-hc64.exe",
    "mpc-be64.exe",
    "potplayermini64.exe",
    "wmplayer.exe",
    "music.ui.exe",
    "video.ui.exe",
    "applemusic.exe",
    "itunes.exe",
    // Launchery i sklepy z grami
    "steam.exe",
    "steamwebhelper.exe",
    "epicgameslauncher.exe",
    "battle.net.exe",
    "riotclientux.exe",
    "riotclientservices.exe",
    "eadesktop.exe",
    "origin.exe",
    "galaxyclient.exe",
    "upc.exe",
    "ubisoftconnect.exe",
    "rockstarlauncher.exe",
    "xboxpcapp.exe",
    "gamebar.exe",
    // Nagrywanie, nakładki i narzędzia
    "obs64.exe",
    "obs32.exe",
    "medal.exe",
    "nvidia app.exe",
    "nvidia overlay.exe",
    "radeonsoftware.exe",
    "amdrssrcext.exe",
    "windowsterminal.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "notepad.exe",
    "code.exe",
    "systemsettings.exe",
    "clipeon.exe",
    "clipper.exe",
    // Asystenci AI i notatki (u mnie: aplikacja Claude nagrywana jako „gra”)
    "claude.exe",
    "chatgpt.exe",
    "obsidian.exe",
    // Celowniki i panele karty dźwiękowej — małe okna na wierzchu gry
    "crosshairx.exe",
    // Zrzuty ekranu (ShareX gra dźwięk przy zrzucie i brał miejsce gry)
    "sharex.exe",
    // Zrzuty ekranu i nagrywanie
    "lightshot.exe",
    "greenshot.exe",
    "snippingtool.exe",
    "screenclippinghost.exe",
    "flameshot.exe",
    "gyazo.exe",
    "gyazowin.exe",
    "bandicam.exe",
    "streamlabs obs.exe",
    "streamlabs desktop.exe",
    "xsplit.core.exe",
    "action.exe",
    "nvcontainer.exe",
    "nvsphelper64.exe",
    "shadowplay.exe",
    "outplayed.exe",
    "overwolf.exe",
    "insights capture.exe",
    "playstv.exe",
    "sunshine.exe",
    // Monitorowanie i podkręcanie
    "msiafterburner.exe",
    "rtss.exe",
    "rivatuner.exe",
    "hwinfo64.exe",
    "hwinfo32.exe",
    "cpuz.exe",
    "gpu-z.exe",
    "hwmonitor.exe",
    "procexp64.exe",
    "processhacker.exe",
    "systeminformer.exe",
    "nzxt cam.exe",
    "icue.exe",
    "lghub.exe",
    "razer synapse 3.exe",
    "razer synapse.exe",
    "armourycrate.exe",
    "signalrgb.exe",
    "openrgb.exe",
    "wallpaper32.exe",
    "wallpaper64.exe",
    "rainmeter.exe",
    "fancontrol.exe",
    "steelseriesgg.exe",
    "steelseriesengine.exe",
    "wootility.exe",
    "voicemeeter.exe",
    "voicemeeter8.exe",
    "voicemeeterpro.exe",
    "nvidia broadcast.exe",
    "equalizerapo.exe",
    // Pliki, system i narzędzia
    "mmc.exe",
    "regedit.exe",
    "control.exe",
    "7zfm.exe",
    "winrar.exe",
    "everything.exe",
    "totalcmd64.exe",
    "notepad++.exe",
    "sublime_text.exe",
    "devenv.exe",
    "idea64.exe",
    "rider64.exe",
    "pycharm64.exe",
    "cursor.exe",
    "windsurf.exe",
    "zed.exe",
    "glazewm.exe",
    "powertoys.exe",
    "powertoys.peek.ui.exe",
    "flowlauncher.exe",
    "keepass.exe",
    "bitwarden.exe",
    "1password.exe",
    "qbittorrent.exe",
    "utorrent.exe",
    "dropbox.exe",
    "onedrive.exe",
    "googledrivefs.exe",
    "winword.exe",
    "excel.exe",
    "powerpnt.exe",
    "outlook.exe",
    "olk.exe",
    "onenote.exe",
    "acrobat.exe",
    "acrord32.exe",
    "sumatrapdf.exe",
    "photos.exe",
    "mspaint.exe",
    "paintdotnet.exe",
    "photoshop.exe",
    "gimp-2.10.exe",
    "figma.exe",
    "blender.exe",
    "notion.exe",
    "anydesk.exe",
    "teamviewer.exe",
    "rustdesk.exe",
    "vmware.exe",
    "virtualboxvm.exe",
    // Komunikatory i muzyka (więcej)
    "vesktop.exe",
    "legcord.exe",
    "webcord.exe",
    "viber.exe",
    "messenger.exe",
    "tidal.exe",
    "deezer.exe",
    "youtube music.exe",
    "foobar2000.exe",
    "aimp.exe",
    "musicbee.exe",
    "mpv.exe",
    "plex.exe",
    "stremio.exe",
    "netflix.exe",
    // Launchery (więcej)
    "playnite.desktopapp.exe",
    "playnite.fullscreenapp.exe",
    "heroic.exe",
    "amazongames.exe",
    "itch.exe",
    "goggalaxy.exe",
    "battlenet.exe",
    "eabackgroundservice.exe",
    "riotclient.exe",
    "leagueclientux.exe",
    "leagueclient.exe",
    "ubisoftgamelauncher.exe",
    "bethesdanetlauncher.exe",
    "minecraftlauncher.exe",
    "curseforge.exe",
    "modrinth app.exe",
    "prismlauncher.exe",
    "r2modman.exe",
    "vortex.exe",
    "faceit.exe",
    "faceitclient.exe",
    "esportal.exe",
    "vanguard.exe",
    "robloxstudiobeta.exe",
    "bloxstrap.exe",
    "fishstrap.exe",
    "steamvr.exe",
    "vrmonitor.exe",
    "oculusclient.exe",
    "virtual desktop.streamer.exe",
    // AI (więcej)
    "copilot.exe",
    "perplexity.exe",
    "lm studio.exe",
    "ollama app.exe",
    "creative.sbcommand.exe",
];

/// Czy ten program może być grą (nazwa pliku, bez względu na wielkość liter).
pub fn mozliwa_gra(proces: &str) -> bool {
    let p = proces.to_ascii_lowercase();
    !p.is_empty() && !POMIJANE.contains(&p.as_str())
}

/// Czy dwie nazwy procesów to ten sam program.
pub fn ten_sam(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn szeroki(tekst: &str) -> Vec<u16> {
    tekst.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Dowolny program na wierzchu nagrywanego ekranu — też przeglądarka czy Discord (do nazwy klipu
/// nagranego w trybie pulpitu). None, gdy na wierzchu jest pulpit, powłoka Windows albo sam Clipeon.
pub fn na_wierzchu(monitor: &str) -> Option<Gra> {
    let okno = unsafe { GetForegroundWindow() };
    if okno.is_invalid() || !na_monitorze(okno, monitor) {
        return None;
    }
    program_z_okna(okno)
}

/// Czy coś gra teraz na pełnym ekranie (wyłączny pełny ekran albo okno bez ramki na cały monitor).
/// Wtedy dymek „Klip zapisany” idzie bez kadru: kadr gry nad tą samą grą nic nie daje, a wyciąganie
/// go z pliku opóźniało dymek i dźwięk.
pub fn pelny_ekran() -> bool {
    use windows::Win32::UI::Shell::{QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
    unsafe {
        if SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE) {
            return true;
        }
        let okno = GetForegroundWindow();
        if okno.is_invalid() || !IsWindowVisible(okno).as_bool() || IsIconic(okno).as_bool() {
            return false;
        }
        // Pulpit i pasek zadań też zajmują cały ekran
        let mut klasa = [0u16; 64];
        let n = GetClassNameW(okno, &mut klasa).max(0) as usize;
        if matches!(String::from_utf16_lossy(&klasa[..n]).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(okno, Some(&mut pid));
        if pid == std::process::id() {
            return false;
        }
        let mut prostokat = windows::Win32::Foundation::RECT::default();
        if GetWindowRect(okno, &mut prostokat).is_err() {
            return false;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(MonitorFromWindow(okno, MONITOR_DEFAULTTONEAREST), &mut info as *mut _ as *mut _).as_bool() {
            return false;
        }
        zakrywa(&prostokat, &info.monitorInfo.rcMonitor)
    }
}

/// Czy okno zakrywa cały monitor.
fn zakrywa(okno: &windows::Win32::Foundation::RECT, monitor: &windows::Win32::Foundation::RECT) -> bool {
    okno.left <= monitor.left && okno.top <= monitor.top && okno.right >= monitor.right && okno.bottom >= monitor.bottom
}

/// Pilnuje, czy na nagrywanym ekranie jest gra (ustawienie „Nagrywaj tylko grę”). Wołane przy każdej
/// klatce, więc okno na wierzchu ocenia od nowa tylko wtedy, gdy się zmieniło (i raz na pół sekundy,
/// gdyby gra zminimalizowała się bez zmiany okna na wierzchu).
pub struct TylkoGra {
    monitor: String,
    /// Wybrana w ustawieniach gra (pusta = każdy program, który może być grą)
    wybrana: String,
    okno: isize,
    sprawdzone: std::time::Instant,
    gra: bool,
}

impl TylkoGra {
    pub fn nowe(monitor: &str, wybrana: &str) -> Self {
        TylkoGra {
            monitor: monitor.to_string(),
            wybrana: wybrana.to_string(),
            okno: 0,
            sprawdzone: std::time::Instant::now(),
            gra: true,
        }
    }

    /// Czy obraz z ekranu można teraz nagrywać. Fałsz, gdy na wierzchu nagrywanego ekranu jest
    /// coś innego niż gra (Discord, przeglądarka, pulpit, przełącznik Alt+Tab, okno Clipeona).
    pub fn mozna_nagrywac(&mut self) -> bool {
        let okno = unsafe { GetForegroundWindow() };
        // Przez ułamek sekundy w trakcie przełączania okien nic nie jest na wierzchu — zostaje poprzednia ocena
        if okno.is_invalid() {
            return self.gra;
        }
        let numer = okno.0 as isize;
        if numer == self.okno && self.sprawdzone.elapsed() < std::time::Duration::from_millis(500) {
            return self.gra;
        }
        self.okno = numer;
        self.sprawdzone = std::time::Instant::now();
        // Okno na innym monitorze nie zasłania gry na nagrywanym
        self.gra = !na_monitorze(okno, &self.monitor)
            || z_okna(okno).is_some_and(|g| self.wybrana.is_empty() || ten_sam(&g.proces, &self.wybrana));
        self.gra
    }
}

/// Numer procesu programu (dla nagrywania dźwięku samej gry). Gdy program ma kilka procesów o tej samej
/// nazwie (np. przeglądarkowy silnik gry), bierzemy główny — ten, którego rodzic nie jest tym samym
/// programem; dźwięk procesów potomnych Windows i tak dołącza.
pub fn pid(proces: &str) -> Option<u32> {
    let procesy = procesy()?;
    let pasujace: Vec<(u32, u32)> =
        procesy.iter().filter(|(_, _, nazwa)| ten_sam(nazwa, proces)).map(|(pid, rodzic, _)| (*pid, *rodzic)).collect();
    glowny(&pasujace)
}

/// Z par (proces, rodzic) tego samego programu: proces, którego rodzic nie jest na liście.
fn glowny(pasujace: &[(u32, u32)]) -> Option<u32> {
    pasujace
        .iter()
        .find(|(_, rodzic)| !pasujace.iter().any(|(p, _)| p == rodzic))
        .or(pasujace.first())
        .map(|(p, _)| *p)
}

/// Lista procesów: (numer, numer rodzica, nazwa pliku). None, gdy Windows nie dał listy.
fn procesy() -> Option<Vec<(u32, u32, String)>> {
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    unsafe {
        let migawka = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut wpis = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut lista = Vec::new();
        let mut dalej = Process32FirstW(migawka, &mut wpis).is_ok();
        while dalej {
            lista.push((wpis.th32ProcessID, wpis.th32ParentProcessID, crate::tekst_utf16(&wpis.szExeFile)));
            dalej = Process32NextW(migawka, &mut wpis).is_ok();
        }
        let _ = CloseHandle(migawka);
        Some(lista)
    }
}

/// Działające programy: (ścieżka .exe, opis z pliku). Do szukania ikony gry po nazwie z metadanych klipu.
pub fn dzialajace_programy() -> Vec<(String, Option<String>)> {
    let mut wynik: Vec<(String, Option<String>)> = Vec::new();
    for (pid, _, nazwa) in procesy().unwrap_or_default() {
        if pid == 0 || !nazwa.to_ascii_lowercase().ends_with(".exe") {
            continue;
        }
        let Some(sciezka) = sciezka_procesu(pid) else { continue };
        if wynik.iter().any(|(s, _)| s.eq_ignore_ascii_case(&sciezka)) {
            continue;
        }
        let opis = opis_z_zasobow(&sciezka).filter(|o| !o.is_empty());
        wynik.push((sciezka, opis));
    }
    wynik
}

/// Czy wybrany program jest uruchomiony. Sprawdzamy listę procesów, nie okien: gra (np. emulator)
/// przy przełączaniu pełnego ekranu albo po zminimalizowaniu na chwilę chowa okno, a to nie znaczy,
/// że się zamknęła.
pub fn dziala(proces: &str) -> bool {
    match procesy() {
        Some(lista) => lista.iter().any(|(_, _, nazwa)| ten_sam(nazwa, proces)),
        // Bez listy procesów zostaje stary sposób: widoczne okna
        None => lista().iter().any(|g| ten_sam(&g.proces, proces)),
    }
}

/// Programy do wyboru w ustawieniach: widoczne, niezminimalizowane okna z tytułem.
pub fn lista() -> Vec<Gra> {
    let mut zebrane: Vec<Gra> = Vec::new();
    let wskaznik = &mut zebrane as *mut Vec<Gra>;
    let _ = unsafe { EnumWindows(Some(zbierz), LPARAM(wskaznik as isize)) };
    zebrane.sort_by_key(|g| g.nazwa.to_lowercase());
    zebrane
}

unsafe extern "system" fn zbierz(okno: HWND, dane: LPARAM) -> BOOL {
    let zebrane = unsafe { &mut *(dane.0 as *mut Vec<Gra>) };
    if let Some(g) = z_okna(okno)
        && !zebrane.iter().any(|x| ten_sam(&x.proces, &g.proces))
    {
        zebrane.push(g);
    }
    TRUE
}

/// Gra z konkretnego okna (None, gdy okno jest niewidoczne, bez tytułu albo nie jest grą).
fn z_okna(okno: HWND) -> Option<Gra> {
    program_z_okna(okno).filter(|g| mozliwa_gra(&g.proces))
}

/// Program z konkretnego okna (None, gdy okno jest niewidoczne, bez tytułu albo to powłoka Windows).
fn program_z_okna(okno: HWND) -> Option<Gra> {
    unsafe {
        if !IsWindowVisible(okno).as_bool() || IsIconic(okno).as_bool() {
            return None;
        }
        let mut tytul = [0u16; 256];
        let dlugosc = GetWindowTextW(okno, &mut tytul);
        let tytul = String::from_utf16_lossy(&tytul[..dlugosc.max(0) as usize]);
        if crate::ffmpeg::czysta_nazwa(&tytul).is_empty() {
            return None;
        }
        let sciezka = sciezka_programu(okno)?;
        let proces = Path::new(&sciezka).file_name()?.to_string_lossy().into_owned();
        if proces.is_empty() || POWLOKA.contains(&proces.to_ascii_lowercase().as_str()) {
            return None;
        }
        let nazwa = opis_pliku(&sciezka).unwrap_or_else(|| crate::ffmpeg::czysta_nazwa(&tytul));
        Some(Gra { nazwa, proces, sciezka })
    }
}

/// Pełna ścieżka pliku .exe programu, do którego należy okno.
fn sciezka_programu(okno: HWND) -> Option<String> {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(okno, Some(&mut pid)) };
    sciezka_procesu(pid)
}

/// Pełna ścieżka pliku .exe procesu o tym numerze.
fn sciezka_procesu(pid: u32) -> Option<String> {
    unsafe {
        if pid == 0 {
            return None;
        }
        // Gry pod anty-cheatem nie wpuszczają nas głębiej, ale sama nazwa pliku zwykle się udaje
        let uchwyt = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut bufor = [0u16; 520];
        let mut dlugosc = bufor.len() as u32;
        let wynik = QueryFullProcessImageNameW(
            uchwyt,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(bufor.as_mut_ptr()),
            &mut dlugosc,
        );
        let _ = CloseHandle(uchwyt);
        wynik.ok()?;
        Some(String::from_utf16_lossy(&bufor[..dlugosc as usize]))
    }
}

/// Ładna nazwa programu z zasobów pliku .exe (pole FileDescription, to samo, co widać
/// w Menedżerze zadań). None, gdy plik nie ma opisu. Strażnik pyta o grę na wierzchu co sekundę,
/// więc opis każdego pliku czytamy z dysku tylko raz.
fn opis_pliku(sciezka: &str) -> Option<String> {
    use crate::Zablokuj;
    static ZNANE: std::sync::Mutex<Vec<(String, Option<String>)>> = std::sync::Mutex::new(Vec::new());
    if let Some((_, opis)) = ZNANE.zablokuj().iter().find(|(s, _)| s == sciezka) {
        return opis.clone();
    }
    let opis = opis_z_zasobow(sciezka).filter(|n| !n.is_empty());
    let mut znane = ZNANE.zablokuj();
    // Lista programów w ustawieniach przechodzi przez wszystkie okna — pamięć nie rośnie bez końca
    if znane.len() >= 64 {
        znane.clear();
    }
    znane.push((sciezka.to_string(), opis.clone()));
    opis
}

fn opis_z_zasobow(sciezka: &str) -> Option<String> {
    unsafe {
        let plik = szeroki(sciezka);
        let rozmiar = GetFileVersionInfoSizeW(PCWSTR(plik.as_ptr()), None);
        if rozmiar == 0 {
            return None;
        }
        let mut dane = vec![0u8; rozmiar as usize];
        GetFileVersionInfoW(PCWSTR(plik.as_ptr()), None, rozmiar, dane.as_mut_ptr() as *mut _).ok()?;

        // Najpierw język i strona kodowa opisu, potem samo pole FileDescription
        let mut wskaznik = std::ptr::null_mut();
        let mut bajtow = 0u32;
        let zapytanie = szeroki(r"\VarFileInfo\Translation");
        if !VerQueryValueW(dane.as_ptr() as *const _, PCWSTR(zapytanie.as_ptr()), &mut wskaznik, &mut bajtow).as_bool()
            || bajtow < 4
        {
            return None;
        }
        let tlumaczenia = std::slice::from_raw_parts(wskaznik as *const u16, (bajtow / 2) as usize);
        let (jezyk, strona) = (tlumaczenia[0], tlumaczenia[1]);
        let zapytanie = szeroki(&format!("\\StringFileInfo\\{jezyk:04x}{strona:04x}\\FileDescription"));
        let mut znakow = 0u32;
        if !VerQueryValueW(dane.as_ptr() as *const _, PCWSTR(zapytanie.as_ptr()), &mut wskaznik, &mut znakow).as_bool()
            || znakow == 0
        {
            return None;
        }
        let opis = std::slice::from_raw_parts(wskaznik as *const u16, znakow as usize);
        // To napis jak w C: koniec na pierwszym NUL-u (za nim bywają śmieci), a w środku nic sterującego
        let opis = opis.split(|&z| z == 0).next().unwrap_or_default();
        Some(crate::ffmpeg::czysta_nazwa(&String::from_utf16_lossy(opis)))
    }
}

/// Ikona programu z pliku .exe jako PNG `rozmiar`×`rozmiar` (do biblioteki klipów). None, gdy plik
/// nie ma ikony albo Windows jej nie dał.
pub fn ikona_png(sciezka: &str, rozmiar: u32) -> Option<Vec<u8>> {
    ikona_png_z(sciezka, 0, rozmiar)
}

/// Ikona numer `indeks` z pliku (.exe, .dll albo .ico — np. ikona ze skrótu) jako PNG.
pub fn ikona_png_z(sciezka: &str, indeks: i32, rozmiar: u32) -> Option<Vec<u8>> {
    ikona_rgba(sciezka, indeks, rozmiar).map(|rgba| crate::png::zakoduj(&rgba, rozmiar, rozmiar))
}

/// Piksele ikony z pliku (RGBA, wiersze od góry).
fn ikona_rgba(sciezka: &str, indeks: i32, rozmiar: u32) -> Option<Vec<u8>> {
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, HBITMAP, HDC, ReleaseDC,
    };
    use windows::Win32::UI::Shell::SHDefExtractIconW;
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

    /// Piksele bitmapy jako BGRA, wiersze od góry.
    unsafe fn piksele(dc: HDC, bitmapa: HBITMAP, n: u32) -> Option<Vec<u8>> {
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: n as i32,
                biHeight: -(n as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bajty = vec![0u8; (n * n * 4) as usize];
        let wiersze =
            unsafe { GetDIBits(dc, bitmapa, 0, n, Some(bajty.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS) };
        (wiersze == n as i32).then_some(bajty)
    }

    if sciezka.is_empty() {
        return None;
    }
    unsafe {
        let plik = szeroki(sciezka);
        let mut ikona = HICON::default();
        SHDefExtractIconW(PCWSTR(plik.as_ptr()), indeks, 0, Some(&mut ikona), None, rozmiar).ok().ok()?;
        if ikona.is_invalid() {
            return None;
        }
        let mut info = ICONINFO::default();
        let wynik = GetIconInfo(ikona, &mut info).ok().and_then(|_| {
            let dc = GetDC(None);
            let kolor = if info.hbmColor.is_invalid() { None } else { piksele(dc, info.hbmColor, rozmiar) };
            let maska = piksele(dc, info.hbmMask, rozmiar);
            ReleaseDC(None, dc);
            let mut bgra = kolor?;
            // Stare ikony nie mają kanału przezroczystości — wtedy bierzemy ją z maski (czarne = widać)
            if bgra.chunks(4).all(|p| p[3] == 0) {
                let maska = maska?;
                for (p, m) in bgra.chunks_mut(4).zip(maska.chunks(4)) {
                    p[3] = if m[0] == 0 { 255 } else { 0 };
                }
            }
            for p in bgra.chunks_mut(4) {
                p.swap(0, 2);
            }
            Some(bgra)
        });
        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(info.hbmColor.into());
        }
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(info.hbmMask.into());
        }
        let _ = DestroyIcon(ikona);
        wynik
    }
}

/// Czy okno jest na nagrywanym ekranie (`monitor` pusty = ekran główny).
fn na_monitorze(okno: HWND, monitor: &str) -> bool {
    unsafe {
        let uchwyt: HMONITOR = MonitorFromWindow(okno, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(uchwyt, &mut info as *mut _ as *mut _).as_bool() {
            return true; // nie wiemy — lepiej pokazać nazwę niż jej nie pokazać
        }
        if monitor.is_empty() {
            return info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
        }
        crate::tekst_utf16(&info.szDevice).eq_ignore_ascii_case(monitor)
    }
}

#[cfg(test)]
mod testy {
    use super::{POMIJANE, glowny, ikona_png, ikona_rgba, mozliwa_gra, ten_sam};

    #[test]
    fn okno_na_caly_monitor_to_pelny_ekran() {
        use windows::Win32::Foundation::RECT;
        let monitor = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };
        assert!(super::zakrywa(&monitor, &monitor));
        // Okno bez ramki bywa o piksel większe niż monitor
        assert!(super::zakrywa(&RECT { left: 1919, top: -1, right: 3841, bottom: 1081 }, &monitor));
        // Zmaksymalizowane okno zostawia pasek zadań, zwykłe okno jest mniejsze
        assert!(!super::zakrywa(&RECT { left: 1920, top: 0, right: 3840, bottom: 1040 }, &monitor));
        assert!(!super::zakrywa(&RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, &monitor));
    }

    #[test]
    fn ikona_z_pliku_exe_ma_przezroczyste_tlo_i_widoczny_rysunek() {
        let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let sciezka = format!(r"{windows}\explorer.exe");
        let rgba = ikona_rgba(&sciezka, 0, 48).expect("brak ikony Eksploratora");
        assert_eq!(rgba.len(), 48 * 48 * 4);
        let alfa: Vec<u8> = rgba.chunks(4).map(|p| p[3]).collect();
        assert!(alfa.contains(&255), "ikona jest cała przezroczysta");
        assert!(alfa.contains(&0), "ikona nie ma przezroczystego tła");
        // Kolory nie są same czarne (zła kolejność kanałów albo pusta bitmapa)
        assert!(rgba.chunks(4).any(|p| p[3] > 0 && (p[0] > 40 || p[1] > 40 || p[2] > 40)));
        let png = ikona_png(&sciezka, 48).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert!(ikona_png("", 48).is_none());
    }

    #[test]
    fn dzwiek_gry_bierze_glowny_proces_programu() {
        // 300 i 400 to procesy potomne 200 (ten sam .exe); 200 ma rodzica spoza programu (launcher)
        assert_eq!(glowny(&[(300, 200), (200, 50), (400, 200)]), Some(200));
        assert_eq!(glowny(&[(7, 1)]), Some(7));
        assert_eq!(glowny(&[]), None);
        // Pętla rodziców (numery procesów wracają do użytku) — bierzemy cokolwiek, byle nie nic
        assert_eq!(glowny(&[(1, 2), (2, 1)]), Some(1));
    }

    #[test]
    fn powloka_i_przegladarki_nie_sa_gra() {
        assert!(!mozliwa_gra("explorer.exe"));
        assert!(!mozliwa_gra("Explorer.exe"));
        assert!(!mozliwa_gra("chrome.exe"));
        assert!(!mozliwa_gra("Clipeon.exe"));
        assert!(!mozliwa_gra(""));
        // Komunikator na wierzchu nie może przejąć ścieżki „Gra”
        assert!(!mozliwa_gra("Discord.exe"));
        assert!(!mozliwa_gra("Spotify.exe"));
        assert!(!mozliwa_gra("steamwebhelper.exe"));
        assert!(!mozliwa_gra("claude.exe"));
        assert!(!mozliwa_gra("ShareX.exe"));
        assert!(!mozliwa_gra("CrosshairX.exe"));
        assert!(POMIJANE.iter().all(|p| *p == p.to_ascii_lowercase()));
        assert!(mozliwa_gra("Cyberpunk2077.exe"));
        assert!(mozliwa_gra("csgo.exe"));
    }

    #[test]
    fn nazwy_procesow_porownujemy_bez_wzgledu_na_wielkosc_liter() {
        assert!(ten_sam("Cyberpunk2077.exe", "cyberpunk2077.EXE"));
        assert!(!ten_sam("csgo.exe", "cs2.exe"));
    }
}
