// macOS: globalne skróty klawiszowe przez wtyczkę Tauri (Carbon RegisterEventHotKey) — działają także,
// gdy gra jest na pierwszym planie. Alt = Option (⌥). Na laptopach F1–F12 to domyślnie klawisze
// jasności/głośności, więc ⌥F10 wciska się z klawiszem fn (albo po zmianie ustawień klawiatury).
//
// Wtyczka rejestruje skróty na wątku głównym i czeka na niego. Rdzeń zmienia skróty z własnych wątków
// (czasem trzymając blokadę, na którą czeka okno w wątku głównym), więc rejestracje i zwolnienia
// wykonuje po kolei osobny wątek — nikt nie czeka na wątek główny z blokadą w ręku.
use crate::Zablokuj;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Modyfikatory w postaci liczby (ten sam kształt co na Windows, żeby config.rs był wspólny).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Modyfikatory(pub u32);

const ALT: u32 = 1;
const CTRL: u32 = 2;
const SHIFT: u32 = 4;
const CMD: u32 = 8;

/// Rozbiera skrót „Alt+F10” na modyfikatory i kod klawisza.
pub fn parsuj(skrot: &str) -> Result<(Modyfikatory, u32), String> {
    let mut modyfikatory = 0;
    let mut klawisz = None;
    for czesc in skrot.split('+').map(|c| c.trim().to_ascii_uppercase()) {
        match czesc.as_str() {
            "ALT" | "OPTION" => modyfikatory |= ALT,
            "CTRL" | "CONTROL" => modyfikatory |= CTRL,
            "SHIFT" => modyfikatory |= SHIFT,
            "WIN" | "CMD" | "COMMAND" => modyfikatory |= CMD,
            k => {
                let kod = match k.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()) {
                    Some(n @ 1..=24) => 0x70 + n - 1,
                    _ if k.len() == 1 && k.chars().all(|c| c.is_ascii_alphanumeric()) => k.as_bytes()[0] as u32,
                    _ => return Err(format!("Nieznany klawisz \"{k}\" w skrócie \"{skrot}\"")),
                };
                if klawisz.replace(kod).is_some() {
                    return Err(format!("Skrót \"{skrot}\" ma więcej niż jeden zwykły klawisz"));
                }
            }
        }
    }
    Ok((Modyfikatory(modyfikatory), klawisz.ok_or(format!("Skrót \"{skrot}\" nie ma zwykłego klawisza"))?))
}

/// Skrót w zapisie wtyczki („Alt+Shift+F10”, „Super+KeyK”).
fn dla_wtyczki(skrot: &str) -> Result<String, String> {
    let (Modyfikatory(m), klawisz) = parsuj(skrot)?;
    let mut czesci = Vec::new();
    for (bit, nazwa) in [(CTRL, "Control"), (ALT, "Alt"), (SHIFT, "Shift"), (CMD, "Super")] {
        if m & bit != 0 {
            czesci.push(nazwa.to_string());
        }
    }
    czesci.push(match klawisz {
        0x70..=0x87 => format!("F{}", klawisz - 0x70 + 1),
        k if (b'0' as u32..=b'9' as u32).contains(&k) => format!("Digit{}", char::from(k as u8)),
        k => format!("Key{}", char::from(k as u8)),
    });
    Ok(czesci.join("+"))
}

type Akcja = Arc<Mutex<Box<dyn Fn() + Send>>>;
type Zglos = Box<dyn Fn(Option<String>) + Send>;

enum Polecenie {
    Zarejestruj { id: u64, skrot: String, akcja: Akcja, zglos: Zglos },
    Zwolnij { id: u64 },
}

static APLIKACJA: OnceLock<tauri::AppHandle> = OnceLock::new();
static KOLEJKA: OnceLock<Mutex<mpsc::Sender<Polecenie>>> = OnceLock::new();
static NUMER: AtomicU64 = AtomicU64::new(1);

/// Ustawiane przy starcie aplikacji (zanim rdzeń poprosi o pierwszy skrót).
pub fn ustaw_aplikacje(app: tauri::AppHandle) {
    let _ = APLIKACJA.set(app);
}

fn kolejka() -> mpsc::Sender<Polecenie> {
    KOLEJKA
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Polecenie>();
            std::thread::Builder::new()
                .name("skroty".into())
                .spawn(move || obsluz(rx))
                .expect("wątek skrótów");
            Mutex::new(tx)
        })
        .zablokuj()
        .clone()
}

/// Wątek skrótów: rejestruje i zwalnia skróty po kolei. Zajęty skrót ponawia co 3 s, dopóki nikt go
/// nie zwolni.
fn obsluz(rx: mpsc::Receiver<Polecenie>) {
    // Skróty czekające na zwolnienie przez inny program: id → (skrót wtyczki, akcja, zgłaszanie)
    let mut czekajace: Vec<(u64, String, Akcja, Zglos)> = Vec::new();
    // Zarejestrowane: id → skrót wtyczki
    let mut zarejestrowane: Vec<(u64, String)> = Vec::new();
    loop {
        let polecenie = match rx.recv_timeout(std::time::Duration::from_secs(3)) {
            Ok(p) => Some(p),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        };
        match polecenie {
            Some(Polecenie::Zarejestruj { id, skrot, akcja, zglos }) => czekajace.push((id, skrot, akcja, zglos)),
            Some(Polecenie::Zwolnij { id }) => {
                czekajace.retain(|c| c.0 != id);
                if let Some(i) = zarejestrowane.iter().position(|z| z.0 == id) {
                    let (_, skrot) = zarejestrowane.remove(i);
                    if let Some(app) = APLIKACJA.get() {
                        let _ = app.global_shortcut().unregister(skrot.as_str());
                    }
                }
                continue;
            }
            None => {}
        }
        // Aplikacja jeszcze startuje: skróty czekają (najwyżej 3 s do następnej próby)
        let Some(app) = APLIKACJA.get() else { continue };
        // Próba rejestracji wszystkich czekających (nowy albo ponowiony po 3 s)
        let mut dalej = Vec::new();
        for (id, skrot, akcja, zglos) in czekajace.drain(..) {
            let a = akcja.clone();
            let wynik = app.global_shortcut().on_shortcut(skrot.as_str(), move |_, _, zdarzenie| {
                if zdarzenie.state == ShortcutState::Pressed {
                    // Akcja (zapis klipu) nie może zatrzymać wątku głównego
                    let a = a.clone();
                    std::thread::spawn(move || (a.zablokuj())());
                }
            });
            match wynik {
                Ok(()) => {
                    zglos(None);
                    zarejestrowane.push((id, skrot));
                }
                Err(e) => {
                    zglos(Some(format!("Skrót {skrot} jest zajęty przez inny program ({e})")));
                    dalej.push((id, skrot, akcja, zglos));
                }
            }
        }
        czekajace = dalej;
    }
}

/// Działający nasłuch skrótu; zniszczenie go zwalnia skrót.
pub struct Nasluch {
    id: u64,
}

impl Drop for Nasluch {
    fn drop(&mut self) {
        let _ = kolejka().send(Polecenie::Zwolnij { id: self.id });
    }
}

/// Rejestruje skrót i wywołuje `akcja` przy każdym naciśnięciu. Gdy skrót jest zajęty przez inny
/// program, zgłasza błąd przez `zglos` i ponawia co 3 s.
pub fn nasluchuj(
    skrot: &str,
    akcja: impl Fn() + Send + 'static,
    zglos: impl Fn(Option<String>) + Send + 'static,
) -> Result<Nasluch, String> {
    let skrot = dla_wtyczki(skrot)?;
    let id = NUMER.fetch_add(1, Ordering::SeqCst);
    kolejka()
        .send(Polecenie::Zarejestruj { id, skrot, akcja: Arc::new(Mutex::new(Box::new(akcja))), zglos: Box::new(zglos) })
        .map_err(|_| "wątek skrótów nie działa".to_string())?;
    Ok(Nasluch { id })
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn skroty_w_zapisie_wtyczki() {
        assert_eq!(dla_wtyczki("Alt+F10").unwrap(), "Alt+F10");
        assert_eq!(dla_wtyczki("ctrl+shift+k").unwrap(), "Control+Shift+KeyK");
        assert_eq!(dla_wtyczki("Win+1").unwrap(), "Super+Digit1");
        assert!(dla_wtyczki("Alt+F10+F9").is_err());
    }
}
