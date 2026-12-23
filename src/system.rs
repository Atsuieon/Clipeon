// Drobne różnice między Windows a macOS w jednym miejscu: data i godzina, foldery programu, wersja
// systemu, język. Duże różnice (przechwytywanie ekranu, dźwięk, dymek) mają własne pliki w src/macos/.

/// Lokalna data i godzina (do nazw plików i dziennika).
pub struct Czas {
    pub rok: u16,
    pub miesiac: u16,
    pub dzien: u16,
    pub godzina: u16,
    pub minuta: u16,
    pub sekunda: u16,
}

#[cfg(windows)]
pub fn teraz() -> Czas {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    Czas { rok: t.wYear, miesiac: t.wMonth, dzien: t.wDay, godzina: t.wHour, minuta: t.wMinute, sekunda: t.wSecond }
}

#[cfg(not(windows))]
pub fn teraz() -> Czas {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        libc::localtime_r(&t, &mut tm);
    }
    Czas {
        rok: (tm.tm_year + 1900) as u16,
        miesiac: (tm.tm_mon + 1) as u16,
        dzien: tm.tm_mday as u16,
        godzina: tm.tm_hour as u16,
        minuta: tm.tm_min as u16,
        sekunda: tm.tm_sec as u16,
    }
}

/// Na macOS reszta kodu (pisana pod Windows) szuka folderów w zmiennych APPDATA, LOCALAPPDATA i USERPROFILE.
/// Ustawiamy je raz, na samym starcie (zanim powstaną inne wątki), na odpowiedniki z macOS:
/// ustawienia i dziennik w ~/Library/Application Support, miniatury w ~/Library/Caches.
#[cfg(not(windows))]
pub fn przygotuj_foldery() {
    let Some(dom) = std::env::var_os("HOME").map(std::path::PathBuf::from) else { return };
    let biblioteka = dom.join("Library");
    for (zmienna, folder) in [
        ("APPDATA", biblioteka.join("Application Support")),
        ("LOCALAPPDATA", biblioteka.join("Caches")),
        ("USERPROFILE", dom.clone()),
    ] {
        if std::env::var_os(zmienna).is_none() {
            // SAFETY: wołane na początku `main`, gdy działa jeszcze tylko jeden wątek
            unsafe { std::env::set_var(zmienna, folder) };
        }
    }
}

#[cfg(windows)]
pub fn przygotuj_foldery() {}

/// Domyślny folder klipów: Wideo\Clipeon na Windows, Filmy/Clipeon na macOS.
pub fn domyslny_folder_klipow() -> std::path::PathBuf {
    let profil = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).unwrap_or_default();
    if cfg!(windows) { profil.join("Videos").join("Clipeon") } else { profil.join("Movies").join("Clipeon") }
}

/// Windows się zamyka albo wylogowuje: zamyka wtedy procesy ffmpeg, a ich „błędy” to nie awaria.
#[cfg(windows)]
pub fn zamykanie_systemu() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

#[cfg(not(windows))]
pub fn zamykanie_systemu() -> bool {
    false
}

/// Język systemu na pierwsze uruchomienie: "pl" albo "en".
#[cfg(windows)]
pub fn jezyk() -> &'static str {
    crate::jezyk::kod_dla_windows(unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() })
}

/// Język systemu na pierwsze uruchomienie: "pl" albo "en" (macOS: pierwszy z preferowanych języków).
#[cfg(not(windows))]
pub fn jezyk() -> &'static str {
    let preferowane = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let pierwszy = preferowane.split(['"', ',', '(', ')', '\n', ' ']).find(|c| !c.trim().is_empty()).unwrap_or("");
    let pierwszy = std::env::var("LANG").ok().filter(|_| pierwszy.is_empty()).unwrap_or_else(|| pierwszy.to_string());
    if pierwszy.to_ascii_lowercase().starts_with("pl") { "pl" } else { "en" }
}

/// Wersja macOS do diagnostyki, np. „macOS 15.1 (24B83)”.
#[cfg(not(windows))]
pub fn wersja_systemu() -> String {
    let wynik = |arg: &str| {
        std::process::Command::new("sw_vers")
            .arg(arg)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    format!("macOS {} ({})", wynik("-productVersion"), wynik("-buildVersion"))
}
