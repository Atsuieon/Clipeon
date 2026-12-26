// Drobne funkcje systemu w jednym miejscu: data i godzina, foldery programu, wersja systemu, język.

/// Lokalna data i godzina (do nazw plików i dziennika).
pub struct Czas {
    pub rok: u16,
    pub miesiac: u16,
    pub dzien: u16,
    pub godzina: u16,
    pub minuta: u16,
    pub sekunda: u16,
}

pub fn teraz() -> Czas {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    Czas { rok: t.wYear, miesiac: t.wMonth, dzien: t.wDay, godzina: t.wHour, minuta: t.wMinute, sekunda: t.wSecond }
}

/// Domyślny folder klipów: Wideo\Clipeon.
pub fn domyslny_folder_klipow() -> std::path::PathBuf {
    let profil = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).unwrap_or_default();
    profil.join("Videos").join("Clipeon")
}

/// Windows się zamyka albo wylogowuje: zamyka wtedy procesy ffmpeg, a ich „błędy” to nie awaria.
pub fn zamykanie_systemu() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

/// Język systemu na pierwsze uruchomienie: "pl" albo "en".
pub fn jezyk() -> &'static str {
    crate::jezyk::kod_dla_windows(unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() })
}
