// Clipeon: lekki "instant replay" — trzyma ostatnie N sekund gry w RAM i zapisuje je na skrót.
// W wersji release bez okna konsoli (program żyje w zasobniku).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Na macOS część wspólnego kodu (drogi przechwytywania z Windows, karty graficzne) jest nieużywana
#![cfg_attr(not(windows), allow(dead_code))]

mod aktualizacje;
mod aplikacja;
#[cfg_attr(not(windows), path = "macos/audio.rs")]
mod audio;
mod bufor;
mod config;
#[cfg_attr(not(windows), path = "macos/dda.rs")]
mod dda;
mod dziennik;
mod dzwiek;
mod edycja;
mod enkodery;
mod ffmpeg;
mod film;
mod glos;
#[cfg_attr(not(windows), path = "macos/gra.rs")]
mod gra;
mod ikona;
#[cfg_attr(not(windows), path = "macos/ikony_gier.rs")]
mod ikony_gier;
mod jezyk;
mod karty;
mod klipy;
mod miks;
mod odzyskiwanie;
mod pamiec;
mod png;
mod pomiar;
mod rozpoznawanie;
#[cfg_attr(not(windows), path = "macos/powiadomienie.rs")]
mod powiadomienie;
mod rdzen;
mod rysunek_dymka;
#[cfg(not(windows))]
#[path = "macos/sck.rs"]
mod sck;
#[cfg_attr(not(windows), path = "macos/schowek.rs")]
mod schowek;
#[cfg_attr(not(windows), path = "macos/skrot.rs")]
mod skrot;
mod sprzatanie;
mod system;
mod ulubione;
mod wideo;
#[cfg_attr(not(windows), path = "macos/zasobnik.rs")]
mod zasobnik;
mod zapis;

/// Blokada odporna na „zatrucie”: gdy inny wątek padł w trakcie blokady, dane i tak są do użycia
/// (wszędzie w Clipeonie wolimy działać dalej niż wyłożyć cały program).
pub trait Zablokuj<T> {
    fn zablokuj(&self) -> std::sync::MutexGuard<'_, T>;
}

impl<T> Zablokuj<T> for std::sync::Mutex<T> {
    fn zablokuj(&self) -> std::sync::MutexGuard<'_, T> {
        self.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Tekst z bufora Windows (UTF-16 zakończony zerem, np. nazwa karty albo ekranu).
pub fn tekst_utf16(t: &[u16]) -> String {
    String::from_utf16_lossy(&t[..t.iter().position(|&c| c == 0).unwrap_or(t.len())])
}

fn main() {
    system::przygotuj_foldery();
    aplikacja::uruchom();
}
