// macOS: Desktop Duplication to mechanizm Windows. Droga „dda-ram” nie jest na Macu proponowana
// (`karty::wyjscie_monitora` zwraca None), więc to tylko zaślepka o tym samym kształcie co dda.rs.
use crate::wideo::{OstatniaKlatka, Statystyki};
use std::sync::{Arc, Mutex};

pub struct Przechwyt;

pub fn uruchom(
    _nazwa: &str,
    _rozmiar: (u32, u32),
    _fps: u32,
    _wspolna: Arc<Mutex<OstatniaKlatka>>,
    _statystyki: Arc<Statystyki>,
    _zglos: impl Fn(String) + Send + 'static,
) -> Result<Przechwyt, String> {
    Err("Desktop Duplication jest tylko na Windows".into())
}
