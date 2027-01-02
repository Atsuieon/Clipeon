// Clipeon: lekki "instant replay" — trzyma ostatnie N sekund gry w RAM i zapisuje je na skrót.
// W wersji release bez okna konsoli (program żyje w zasobniku).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Tylko Windows. Wersja na Maca (1.6.0) jest w historii gita (usunięta w 1.6.5).
#[cfg(not(windows))]
compile_error!("Clipeon działa tylko na Windows");

mod aktualizacje;
mod aplikacja;
mod audio;
mod bufor;
mod config;
mod dda;
mod dziennik;
mod dzwiek;
mod edycja;
mod enkodery;
mod ffmpeg;
mod film;
mod glos;
mod gra;
mod ikona;
mod ikony_gier;
mod jezyk;
mod karty;
mod klipy;
mod miks;
mod mikser;
mod odzyskiwanie;
mod pamiec;
mod png;
mod pomiar;
mod rozpoznawanie;
mod powiadomienie;
mod rdzen;
mod rysunek_dymka;
mod schowek;
mod skrot;
mod sprzatanie;
mod system;
mod ulubione;
mod wideo;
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
    aplikacja::uruchom();
}
