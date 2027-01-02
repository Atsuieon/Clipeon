// Dziennik zdarzeń w %APPDATA%\Clipeon\logs\clipeon.log (z rotacją: najwyżej 3 pliki po 1 MB).
// Trafiają tu błędy, wznowienia nagrywania i awarie wątków — żeby dało się sprawdzić, co się stało.
use crate::Zablokuj;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

const MAKS_ROZMIAR: u64 = 1_000_000;
const PLIKOW: u32 = 3;

pub fn folder() -> PathBuf {
    let baza = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    baza.join("Clipeon").join("logs")
}

pub fn plik() -> PathBuf {
    folder().join("clipeon.log")
}

fn znacznik_czasu() -> String {
    let t = crate::system::teraz();
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.rok, t.miesiac, t.dzien, t.godzina, t.minuta, t.sekunda)
}

/// Dopisuje linię do dziennika (i na konsolę w wersji debug).
pub fn zapisz(poziom: &str, tekst: &str) {
    static ZAMEK: Mutex<()> = Mutex::new(());
    let _z = ZAMEK.zablokuj();
    eprintln!("[{poziom}] {tekst}");
    let (folder, sciezka) = (folder(), plik());
    let _ = std::fs::create_dir_all(&folder);
    // Rotacja: clipeon.log -> clipeon.1.log -> clipeon.2.log
    if std::fs::metadata(&sciezka).is_ok_and(|m| m.len() > MAKS_ROZMIAR) {
        for i in (1..PLIKOW).rev() {
            let z = if i == 1 { sciezka.clone() } else { folder.join(format!("clipeon.{}.log", i - 1)) };
            let _ = std::fs::rename(z, folder.join(format!("clipeon.{i}.log")));
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&sciezka) {
        let _ = writeln!(f, "{} [{poziom}] {tekst}", znacznik_czasu());
    }
}

/// Wpisy okresowe (statystyki nagrywania, mikrofon — co minutę) trafiają do dziennika co
/// `CO_ILE_WPISOW` razy, gdy wszystko jest w porządku, a od razu, gdy coś jest nie tak. Do 1.6.5 szły
/// co minutę zawsze: ok. 0,6 KB na minutę wypychało z dziennika wszystko inne po ok. 30 h.
pub struct Rzadziej {
    /// Ile wpisów pominięto od ostatniego zapisanego (None = jeszcze żadnego)
    pominiete: Option<u32>,
}

pub const CO_ILE_WPISOW: u32 = 10;

impl Rzadziej {
    pub const fn nowe() -> Self {
        Rzadziej { pominiete: None }
    }

    /// Czy ten wpis zapisać: pierwszy, nietypowy albo co `CO_ILE_WPISOW`.
    pub fn wpisac(&mut self, nietypowy: bool) -> bool {
        let wpisac = nietypowy || self.pominiete.is_none_or(|n| n + 1 >= CO_ILE_WPISOW);
        self.pominiete = if wpisac { Some(0) } else { self.pominiete.map(|n| n + 1) };
        wpisac
    }

    /// Nowa sesja: jej pierwszy wpis idzie od razu.
    pub fn od_nowa(&mut self) {
        self.pominiete = None;
    }
}

pub fn info(tekst: &str) {
    zapisz("INFO", tekst);
}

pub fn blad(tekst: &str) {
    zapisz("BŁĄD", tekst);
}

/// Awaria wątku (panic) trafia do dziennika; program działa dalej, a strażnik nagrywania
/// wznowi to, co przestało działać.
pub fn przechwytuj_awarie() {
    std::panic::set_hook(Box::new(|info| {
        let gdzie = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let co = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let watek = std::thread::current().name().unwrap_or("bez nazwy").to_string();
        zapisz("AWARIA", &format!("wątek {watek}: {co} ({gdzie})"));
        // Awaria głównego wątku kończy cały program — wracamy sami
        if watek == "main" {
            crate::odzyskiwanie::po_awarii_glownego_watku();
        }
    }));
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn wpisy_okresowe_co_dziesiaty_a_nietypowe_od_razu() {
        let mut r = Rzadziej::nowe();
        let wpisane: Vec<bool> = (0..21).map(|_| r.wpisac(false)).collect();
        let numery: Vec<usize> = wpisane.iter().enumerate().filter(|(_, w)| **w).map(|(i, _)| i).collect();
        assert_eq!(numery, [0, 10, 20]);
        // Nietypowy wpis idzie od razu i liczy się od niego od nowa
        assert!(!r.wpisac(false));
        assert!(r.wpisac(true));
        assert!((0..9).all(|_| !r.wpisac(false)));
        assert!(r.wpisac(false));
        // Nowa sesja: pierwszy wpis od razu
        r.od_nowa();
        assert!(r.wpisac(false));
    }
}
