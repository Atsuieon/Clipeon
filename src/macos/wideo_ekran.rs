// macOS: monitory i przechwytywanie ekranu dla drogi „Potok” (podmoduł `wideo`). Etap 0 wersji na Maca —
// jeszcze bez przechwytywania: przyjdzie z ScreenCaptureKit, który odda klatki BGRA do `OstatniaKlatka`
// tak jak Windows Graphics Capture. Reszta nagrywania (enkoder, bufor, zapis) jest wspólna.
use super::{Blad, InfoMonitora, OstatniaKlatka, Problem, Statystyki};
use std::sync::{Arc, Mutex};

/// Komunikat, dopóki nagrywanie na macOS nie jest gotowe.
const JESZCZE_NIE: &str = "Nagrywanie ekranu na macOS będzie w następnej wersji";

/// Monitor do nagrywania.
pub(super) struct Monitor;

impl Monitor {
    pub(super) fn width(&self) -> Result<u32, Blad> {
        Err(JESZCZE_NIE.into())
    }

    pub(super) fn height(&self) -> Result<u32, Blad> {
        Err(JESZCZE_NIE.into())
    }
}

pub fn etykieta_ekranu(_nazwa_urzadzenia: &str) -> String {
    "Ekran".to_string()
}

pub fn trwaly_id(_nazwa_urzadzenia: &str) -> Option<String> {
    None
}

/// Monitory do wyboru w oknie (pusta lista = okno nie pokazuje wyboru ekranu).
pub fn monitory() -> Vec<InfoMonitora> {
    Vec::new()
}

pub(super) fn znajdz_monitor(_nazwa: &str, _id: &str) -> Result<(Monitor, String, bool), Blad> {
    Err(JESZCZE_NIE.into())
}

pub fn monitor_wrocil(_nazwa: &str, _id: &str) -> bool {
    false
}

/// Co umie przechwytywanie w tym systemie. macOS nie rysuje żółtej ramki.
pub(super) struct Mozliwosci {
    pub(super) bez_ramki: bool,
}

pub(super) fn mozliwosci_przechwytywania() -> &'static Mozliwosci {
    &Mozliwosci { bez_ramki: true }
}

/// Uchwyt do zatrzymania przechwytywania.
pub(super) struct Sterowanie;

impl Sterowanie {
    pub(super) fn stop(self) -> Result<(), Blad> {
        Ok(())
    }
}

pub(super) fn uruchom_przechwyt(
    _monitor: &Monitor,
    _rozmiar: (u32, u32),
    _fps: u32,
    _problem: &Problem,
    _statystyki: &Arc<Statystyki>,
) -> Result<(Sterowanie, Arc<Mutex<OstatniaKlatka>>), Blad> {
    Err(JESZCZE_NIE.into())
}
