// macOS: szukanie ikony gry po samej nazwie (na Windows: skróty menu Start). Na Macu ikonę da
// NSWorkspace razem z rozpoznawaniem gry, więc tu nic nie szukamy.

/// Plik z ikoną i jej numer w pliku.
#[derive(Debug, PartialEq)]
pub struct Zrodlo {
    pub plik: String,
    pub indeks: i32,
}

pub fn znajdz(_nazwa: &str) -> Option<Zrodlo> {
    None
}
