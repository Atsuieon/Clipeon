// macOS: rozpoznawanie gry na wierzchu. Etap 0 wersji na Maca — jeszcze bez rozpoznawania (przyjdzie
// z NSWorkspace: aplikacja na wierzchu, jej nazwa i ikona). Typy takie same jak w gra.rs dla Windows.

/// Program, który Clipeon uznaje za grę.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Gra {
    /// Ładna nazwa, np. „Cyberpunk 2077”
    pub nazwa: String,
    /// Nazwa programu (po niej zapamiętujemy wybór)
    pub proces: String,
    /// Pełna ścieżka programu (z niej bierzemy ikonę); pusta, gdy nie wiadomo
    #[serde(skip)]
    pub sciezka: String,
}

/// Programy, które nigdy nie są grą.
const POMIJANE: &[&str] = &["finder", "clipeon", "dock", "systemuiserver", "loginwindow", "terminal", "claude"];

/// Czy ten program może być grą.
pub fn mozliwa_gra(proces: &str) -> bool {
    let p = proces.to_ascii_lowercase();
    !p.is_empty() && !POMIJANE.contains(&p.trim_end_matches(".app"))
}

/// Czy dwie nazwy programów to ten sam program.
pub fn ten_sam(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Program na wierzchu nagrywanego ekranu (na razie nieznany).
pub fn na_wierzchu(_monitor: &str) -> Option<Gra> {
    None
}

/// „Nagrywaj tylko grę”: bez rozpoznawania okna na wierzchu nagrywamy zawsze.
pub struct TylkoGra;

impl TylkoGra {
    pub fn nowe(_monitor: &str, _wybrana: &str) -> Self {
        TylkoGra
    }

    pub fn mozna_nagrywac(&mut self) -> bool {
        true
    }
}

pub fn pid(_proces: &str) -> Option<u32> {
    None
}

/// Czy wybrana gra działa. Bez rozpoznawania przyjmujemy, że tak — inaczej przy wybranej grze
/// nagrywanie nigdy by nie ruszyło.
pub fn dziala(_proces: &str) -> bool {
    true
}

/// Gry do wyboru w ustawieniach.
pub fn lista() -> Vec<Gra> {
    Vec::new()
}

pub fn ikona_png(_sciezka: &str, _rozmiar: u32) -> Option<Vec<u8>> {
    None
}

pub fn ikona_png_z(_sciezka: &str, _indeks: i32, _rozmiar: u32) -> Option<Vec<u8>> {
    None
}
