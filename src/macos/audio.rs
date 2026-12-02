// macOS: nagrywanie dźwięku. Etap 0 wersji na Maca — jeszcze bez nagrywania (dźwięk systemu i gry
// przyjdzie z ScreenCaptureKit, mikrofon z AVFoundation). Typy są takie same jak w audio.rs dla Windows,
// żeby rdzeń był wspólny.
use crate::bufor::WspolnyBufor;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;

/// Skąd nagrywamy dźwięk.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zrodlo {
    /// Dźwięk systemowy
    System,
    /// Domyślny mikrofon
    Mikrofon,
    /// Sama gra
    Gra,
    /// Wszystko poza grą (Discord, muzyka, przeglądarka)
    Reszta,
}

/// Numer procesu gry dla ścieżek „Gra” i „Discord i reszta” (0 = gry nie widać).
pub type CelDzwieku = Arc<AtomicU32>;

/// Osobny dźwięk gry: na macOS przyjdzie z ScreenCaptureKit (wykluczanie aplikacji), na razie go nie ma.
pub fn dzwiek_procesu_dostepny() -> bool {
    false
}

/// Co nagrywanie dźwięku zgłasza rdzeniowi.
#[allow(dead_code)]
pub enum Zgloszenie {
    Dziala,
    Przelaczanie,
    Blad(String),
    Uwaga { opis: Option<String>, krotko: String },
}

/// Działające nagrywanie dźwięku; zniszczenie go kończy nagrywanie.
pub struct Audio;

/// Na razie nic nie nagrywa (obraz też jeszcze nie — rdzeń pokaże o tym komunikat), tylko zapisuje to w dzienniku.
pub fn uruchom(
    zrodlo: Zrodlo,
    _wybrane: String,
    _bitrate_kbps: u32,
    _bufor: WspolnyBufor,
    _cel: CelDzwieku,
    _zglos: impl Fn(Zgloszenie) + Send + 'static,
) -> Audio {
    crate::dziennik::info(&format!("Dźwięk ({zrodlo:?}): na macOS jeszcze nie nagrywa"));
    Audio
}

/// Mikrofon do pokazania w ustawieniach.
#[derive(serde::Serialize)]
pub struct Mikrofon {
    pub id: String,
    pub nazwa: String,
    pub domyslny: bool,
}

/// Lista mikrofonów: na macOS przyjdzie z AVFoundation, na razie pusta (ustawienia pokażą „domyślny”).
pub fn mikrofony() -> Vec<Mikrofon> {
    Vec::new()
}
