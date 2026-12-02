// macOS: dymek „Klip zapisany”. Etap 0 wersji na Maca — dymka jeszcze nie ma (na Windows to natywne
// okno GDI). Przyjdzie jako małe okno nad grą; do tego czasu dymek trafia tylko do dziennika.
pub use crate::rysunek_dymka::{Kadr, Wybor, czas, rozmiar_kadru};
use std::sync::atomic::{AtomicU64, Ordering};

static ZAMOWIONY: AtomicU64 = AtomicU64::new(0);

pub fn ukryj() {
    ZAMOWIONY.fetch_add(1, Ordering::SeqCst);
}

pub fn zamow() -> u64 {
    ZAMOWIONY.fetch_add(1, Ordering::SeqCst) + 1
}

pub fn aktualny(zamowienie: u64) -> bool {
    ZAMOWIONY.load(Ordering::SeqCst) == zamowienie
}

/// Gdzie pokazać dymek (prawy górny róg ekranu).
#[allow(dead_code)]
pub struct Miejsce {
    pub prawa: i32,
    pub gora: i32,
    pub skala: f32,
}

pub fn pokaz(
    _miejsce: Miejsce,
    tytul: &str,
    opis: &str,
    _blad: bool,
    _trwale: bool,
    _klik: Option<Box<dyn FnOnce() + Send>>,
    _kadr: Option<Kadr>,
) {
    crate::dziennik::info(&format!("Dymek: {tytul} — {opis}"));
}

pub fn pokaz_z_przyciskiem(_miejsce: Miejsce, tytul: &str, opis: &str, _przycisk: &str, _sekundy: f32, _klik: Box<dyn FnOnce(Wybor) + Send>) {
    crate::dziennik::info(&format!("Dymek: {tytul} — {opis}"));
}
