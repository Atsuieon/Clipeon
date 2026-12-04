// macOS: szukanie ikony gry po samej nazwie z klipu (starsze klipy bez zapisanej ikony). Najpierw działające
// aplikacje, potem paczki .app w Aplikacjach i w bibliotece Steama — ikonę z paczki daje gra::ikona_png.
use std::path::PathBuf;

/// Plik z ikoną i jej numer w pliku (na Macu zawsze 0 — ikona jest w paczce .app).
#[derive(Debug, PartialEq)]
pub struct Zrodlo {
    pub plik: String,
    pub indeks: i32,
}

/// Litery i cyfry małymi literami: „Counter-Strike 2” → „counterstrike2”.
fn uprosc(tekst: &str) -> String {
    tekst.chars().filter(|z| z.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Skąd wziąć ikonę programu o tej nazwie (None, gdy nic nie pasuje).
pub fn znajdz(nazwa: &str) -> Option<Zrodlo> {
    let klucz = uprosc(nazwa);
    if klucz.chars().count() < 2 {
        return None;
    }
    for (sciezka, opis) in crate::gra::dzialajace_programy() {
        let plik = PathBuf::from(&sciezka).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if opis.as_deref().is_some_and(|o| uprosc(o) == klucz) || uprosc(&plik) == klucz {
            return Some(Zrodlo { plik: sciezka, indeks: 0 });
        }
    }
    paczki().into_iter().find(|p| p.file_stem().is_some_and(|s| uprosc(&s.to_string_lossy()) == klucz)).map(|p| Zrodlo {
        plik: p.to_string_lossy().into_owned(),
        indeks: 0,
    })
}

/// Paczki .app z Aplikacji (systemowych i użytkownika) i z gier Steama (dwa poziomy w głąb).
fn paczki() -> Vec<PathBuf> {
    let dom = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let mut foldery = vec![PathBuf::from("/Applications"), dom.join("Applications")];
    let steam = dom.join("Library/Application Support/Steam/steamapps/common");
    if let Ok(gry) = std::fs::read_dir(&steam) {
        foldery.extend(gry.flatten().map(|g| g.path()));
    }
    let mut wynik = Vec::new();
    for folder in foldery {
        let Ok(wpisy) = std::fs::read_dir(&folder) else { continue };
        for w in wpisy.flatten() {
            let p = w.path();
            if p.extension().is_some_and(|e| e == "app") {
                wynik.push(p);
            } else if p.is_dir()
                && let Ok(glebiej) = std::fs::read_dir(&p)
            {
                // Np. /Applications/Gry/X.app albo Steam/common/Gra/Gra.app/…
                wynik.extend(glebiej.flatten().map(|g| g.path()).filter(|g| g.extension().is_some_and(|e| e == "app")));
            }
        }
    }
    wynik
}
