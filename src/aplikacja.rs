// Warstwa Tauri: ikona w zasobniku z menu, okno (Klipy / Ustawienia) tworzone na żądanie
// i niszczone po zamknięciu (w tle zostaje tylko rdzeń nagrywania), komendy dla UI, powiadomienia.
use crate::jezyk::{t, wybierz};
use crate::config::Config;
use crate::ikona;
use crate::klipy;
use crate::rdzen::{Rdzen, Stan, Zdarzenie};
use serde::Serialize;
use std::path::PathBuf;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::Color;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, Wry};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_dialog::DialogExt;

const ID_ZASOBNIKA: &str = "glowna";

/// Pozycje menu, których tekst się zmienia.
struct PozycjeMenu {
    stan: MenuItem<Wry>,
    aktualizacja: MenuItem<Wry>,
    zapisz: MenuItem<Wry>,
    log: MenuItem<Wry>,
    folder: MenuItem<Wry>,
    biblioteka: MenuItem<Wry>,
    ustawienia: MenuItem<Wry>,
    zamknij: MenuItem<Wry>,
    pauza: MenuItem<Wry>,
    film: MenuItem<Wry>,
    tryb_gra: CheckMenuItem<Wry>,
    tryb_pulpit: CheckMenuItem<Wry>,
}

/// Pozwala oknu czytać pliki z folderu przez protokół asset:. Tauri porównuje ścieżki kanoniczne
/// (z przedrostkiem \\?\), więc folder musi istnieć i być podany w tej samej postaci.
fn pozwol_na_folder(app: &AppHandle, folder: &std::path::Path) {
    let _ = std::fs::create_dir_all(folder);
    let kanoniczny = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
    // Rekurencyjnie: klipy leżą w podfolderach miesięcy (2026-11), a starsze prosto w folderze
    let _ = app.asset_protocol_scope().allow_directory(kanoniczny, true);
}

fn tekst_zapisu(cfg: &Config) -> String {
    wybierz(
        format!("Zapisz ostatnie {} s\t{}", cfg.bufor_sekundy, cfg.skrot),
        format!("Save the last {} s\t{}", cfg.bufor_sekundy, cfg.skrot),
    )
}

fn tekst_aktualizacji(wersja: &str) -> String {
    wybierz(format!("Aktualizuj do wersji {wersja}"), format!("Update to version {wersja}"))
}

fn tekst_filmu(cfg: &Config, trwa: bool) -> String {
    format!("{}\t{}", t(if trwa { "Zakończ film" } else { "Nagraj film" }), cfg.skrot_filmu)
}

/// Długość filmu słowami: „45 s”, „12 min 5 s”, „1 godz. 3 min” (po angielsku „1 h 3 min”).
fn dlugosc_slowami(sekundy: f64) -> String {
    let s = sekundy.round() as u64;
    let godz = if crate::jezyk::en() { "h" } else { "godz." };
    match (s / 3600, s % 3600 / 60, s % 60) {
        (0, 0, s) => format!("{s} s"),
        (0, m, s) => format!("{m} min {s} s"),
        (g, m, _) => format!("{g} {godz} {m} min"),
    }
}

/// Okno właśnie powstaje (w osobnym wątku, trwa to około sekundy). Bez tego drugie „pokaż okno” w tym
/// czasie — podwójne kliknięcie ikony przy zegarze albo druga kopia programu — tworzyło drugie okno,
/// z którego jedno było zepsute.
static TWORZE_OKNO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Pokazuje okno na danej zakładce ("klipy" / "ustawienia"); tworzy je, jeśli zostało zamknięte.
fn pokaz_okno(app: &AppHandle, zakladka: &str) {
    use std::sync::atomic::Ordering;
    if let Some(okno) = app.get_webview_window("main") {
        let _ = okno.emit("zakladka", zakladka);
        let _ = okno.unminimize();
        let _ = okno.show();
        let _ = okno.set_focus();
        return;
    }
    if TWORZE_OKNO.swap(true, Ordering::SeqCst) {
        // Okno już powstaje i za chwilę się pokaże
        return;
    }
    // Tworzenie okna z obsługi zdarzenia potrafi zakleszczyć się na Windows — robimy to z innego wątku
    let (app, url) = (app.clone(), format!("index.html#{zakladka}"));
    std::thread::spawn(move || {
        // Zdejmujemy znacznik także wtedy, gdy tworzenie się wywróci
        struct Koniec;
        impl Drop for Koniec {
            fn drop(&mut self) {
                TWORZE_OKNO.store(false, Ordering::SeqCst);
            }
        }
        let _koniec = Koniec;
        let wynik = WebviewWindowBuilder::new(&app, "main", WebviewUrl::App(url.into()))
            .title("Clipeon")
            .inner_size(1200.0, 760.0)
            .min_inner_size(760.0, 520.0)
            .background_color(Color(0, 0, 0, 255))
            // Bez sprzętowych nakładek wideo: w oknach z przezroczystością (np. nieaktywne okna
            // w GlazeWM) taka nakładka znika i podgląd klipu jest pusty
            .additional_browser_args(&argumenty_okna())
            // Bez systemowej ramki (pasek tytułu w kolorze akcentu Windows); własny pasek jest w UI.
            // Cień zostaje, więc Windows 11 nadal zaokrągla rogi i pozwala zmieniać rozmiar.
            .decorations(false)
            .shadow(true)
            .build();
        match wynik {
            Ok(okno) => ciemna_obwodka(&okno),
            Err(e) => crate::dziennik::blad(&format!("Nie udało się otworzyć okna: {e}")),
        }
    });
}

/// Argumenty WebView2 okna. `CLIPEON_PORT_TESTU` (tylko test prawdziwego okna, testy/prawdziwe-okno.mjs)
/// włącza port debugowania, przez który test klika w okno jak użytkownik.
fn argumenty_okna() -> String {
    let mut a = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-direct-composition-video-overlays".to_string();
    if let Some(port) = std::env::var("CLIPEON_PORT_TESTU").ok().and_then(|p| p.parse::<u16>().ok()) {
        a.push_str(&format!(" --remote-debugging-port={port}"));
    }
    a
}

/// Windows 11 rysuje wokół okna obwódkę w kolorze akcentu (u użytkownika zielonym) — ustawiamy ciemną.
#[cfg(windows)]
fn ciemna_obwodka(okno: &tauri::WebviewWindow) {
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Dwm::{DWMWA_BORDER_COLOR, DwmSetWindowAttribute};
    let Ok(uchwyt) = okno.hwnd() else { return };
    let kolor = COLORREF(0x001A_1A1A); // 0x00BBGGRR
    unsafe {
        let _ = DwmSetWindowAttribute(
            HWND(uchwyt.0 as _),
            DWMWA_BORDER_COLOR,
            &kolor as *const _ as *const _,
            std::mem::size_of::<COLORREF>() as u32,
        );
    }
}

/// macOS nie rysuje kolorowej obwódki okna.
#[cfg(not(windows))]
fn ciemna_obwodka(_okno: &tauri::WebviewWindow) {}

/// Ustawia widoczność ikony przy zegarze i zapamiętuje, że Clipeon już to zrobił.
/// Windows czyta to ustawienie tylko przy dodawaniu ikony, więc po zapisie dodajemy ją ponownie.
fn ustaw_ikone(app: &AppHandle, rdzen: &Rdzen, widoczna: bool) {
    let (r, app) = (rdzen.clone(), app.clone());
    crate::zasobnik::ustaw_w_tle(widoczna, move || {
        r.zmien_bez_restartu(|c| c.ikona_ustawiona = true);
        if let Some(t) = app.tray_by_id(ID_ZASOBNIKA) {
            let _ = t.set_visible(false);
            std::thread::sleep(std::time::Duration::from_millis(300));
            let _ = t.set_visible(true);
        }
    });
}

/// Odświeża ikonę, podpowiedź i menu zasobnika według stanu rdzenia.
fn pokaz_stan(app: &AppHandle, stan: &Stan) {
    let (kolor, opis) = if let Some(b) = stan.bledy.first() {
        (ikona::CZERWONY, t(b))
    } else if let Some(p) = &stan.wznawianie {
        (ikona::ZOLTY, wybierz(format!("Wznawiam nagrywanie ({p})…"), format!("Resuming recording ({p})…")))
    } else if let Some(p) = &stan.przelaczanie {
        (ikona::ZOLTY, wybierz(format!("Przełączam {p} na nowe urządzenie…"), format!("Switching {p} to the new device…")))
    } else if stan.pauza {
        (ikona::SZARY, t("Nagrywanie wstrzymane"))
    } else if stan.czeka_na_gre {
        (ikona::SZARY, wybierz(format!("Czekam na {}", stan.wybrana_gra), format!("Waiting for {}", stan.wybrana_gra)))
    } else if stan.tryb == crate::config::TRYB_PULPIT {
        (ikona::ZIELONY, wybierz(format!("Nagrywa pulpit ({})", stan.ekran), format!("Recording the desktop ({})", stan.ekran)))
    } else {
        // Przy rozpoznanej grze widać, co dokładnie jest nagrywane
        match &stan.gra {
            Some(g) => (ikona::ZIELONY, wybierz(format!("Nagrywa: {g}"), format!("Recording: {g}"))),
            None => (ikona::ZIELONY, t("Nagrywa")),
        }
    };
    // Trwający film widać w podpowiedzi ikony
    let opis = match stan.film {
        Some(s) if kolor == ikona::ZIELONY => format!("{opis} · {} {}", t("film"), dlugosc_slowami(s as f64)),
        _ => opis,
    };
    if let Some(t) = app.tray_by_id(ID_ZASOBNIKA) {
        let _ = t.set_icon(Some(ikona::ikona(kolor)));
        // Windows przycina podpowiedź do 127 znaków
        let _ = t.set_tooltip(Some(format!("Clipeon — {opis}").chars().take(120).collect::<String>()));
    }
    if let Some(m) = app.try_state::<PozycjeMenu>() {
        let znak = if kolor == ikona::ZIELONY { "●" } else { "○" };
        let _ = m.stan.set_text(format!("{znak} {}", opis.chars().take(70).collect::<String>()));
        let _ = m.pauza.set_text(t(if stan.pauza { "Wznów nagrywanie" } else { "Wstrzymaj nagrywanie" }));
        if let Some(r) = app.try_state::<Rdzen>() {
            let _ = m.film.set_text(tekst_filmu(&r.config(), stan.film.is_some()));
        }
        let _ = m.film.set_enabled(!stan.film_zapis);
        let pulpit = stan.tryb == crate::config::TRYB_PULPIT;
        let _ = m.tryb_gra.set_checked(!pulpit);
        let _ = m.tryb_pulpit.set_checked(pulpit);
    }
    let _ = app.emit("stan", stan);
}

fn obsluz_zdarzenie(app: &AppHandle, z: Zdarzenie) {
    let cfg = app.try_state::<Rdzen>().map(|r| r.config()).unwrap_or_default();
    match z {
        Zdarzenie::Stan(s) => pokaz_stan(app, &s),
        Zdarzenie::Zapisano(klip) => {
            let plik = klip.plik.clone();
            if cfg.powiadomienie_zapisu {
                let opis = dlugosc_slowami(f64::from(cfg.bufor_sekundy));
                let zapas = wybierz(format!("Ostatnie {opis}"), format!("Last {opis}"));
                pokaz_dymek_klipu(app, &plik, "Klip zapisany", &zapas, Dymek::Klip(klip), cfg.dzwiek_zapisu);
            } else if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj();
            }
            let _ = app.emit("klip-zapisany", plik);
            // Po zapisie pilnujemy limitów folderu (jeśli sprzątanie jest włączone)
            std::thread::spawn(move || crate::sprzatanie::sprzataj(&cfg.folder_klipow, cfg.sprzatanie_dni, cfg.sprzatanie_gb));
        }
        // Błąd pokazujemy zawsze — inaczej użytkownik myślałby, że klip jest zapisany
        Zdarzenie::BladZapisu(e) => {
            if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj_blad();
            }
            if crate::ffmpeg::to_blokada(&e) {
                pokaz_dymek_blokady(app, "Nie udało się zapisać klipu", &e, false);
            } else {
                pokaz_dymek(app, "Nie udało się zapisać klipu", &e, crate::powiadomienie::Znak::Blad, false);
            }
        }
        // Clipeon nie nagrywa: dymek wisi do czasu naprawy albo kliknięcia (kliknięcie otwiera okno)
        Zdarzenie::Alarm(Some(opis)) => {
            if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj_blad();
            }
            if crate::ffmpeg::to_blokada(&opis) {
                pokaz_dymek_blokady(app, "Clipeon nie nagrywa", &opis, true);
            } else {
                pokaz_dymek(app, "Clipeon nie nagrywa", &opis, crate::powiadomienie::Znak::Blad, true);
            }
        }
        Zdarzenie::Uwaga { tytul, opis } => pokaz_dymek(app, &tytul, &opis, crate::powiadomienie::Znak::Uwaga, false),
        // Mikrofon chyba nie nagrywa głosu: własny dźwięk ostrzeżenia (inny niż błąd i zapis) i dymek
        Zdarzenie::UwagaMikrofonu(opis) => {
            if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj_uwage();
            }
            pokaz_dymek(app, "Problem z mikrofonem", &opis, crate::powiadomienie::Znak::Uwaga, false);
        }
        // Obraz z ekranu jest całkiem czarny: dźwięk ostrzeżenia i dymek; gdy wróci, krótki dymek bez dźwięku
        Zdarzenie::UwagaObrazu(Some(opis)) => {
            if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj_uwage();
            }
            pokaz_dymek(app, "Nagranie jest czarne", &opis, crate::powiadomienie::Znak::Uwaga, false);
        }
        Zdarzenie::UwagaObrazu(None) => {
            pokaz_dymek(app, "Obraz znów się nagrywa", "Na nagrywanym ekranie znów coś widać", crate::powiadomienie::Znak::Ok, false);
        }
        Zdarzenie::Alarm(None) => {
            crate::powiadomienie::ukryj();
            pokaz_dymek(app, "Nagrywanie znów działa", "Clipeon sam wznowił nagrywanie", crate::powiadomienie::Znak::Ok, false);
        }
        // Film: czerwona kropka = nagrywa się
        Zdarzenie::FilmStart => {
            if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj();
            }
            let mut opis = if cfg.skrot_filmu.is_empty() {
                t("Stop w oknie albo przy zegarze")
            } else {
                wybierz(format!("{} kończy nagrywanie", cfg.skrot_filmu), format!("{} ends the recording", cfg.skrot_filmu))
            };
            if !cfg.skrot_znacznika.is_empty() {
                let z = &cfg.skrot_znacznika;
                opis.push_str(&wybierz(format!(", {z} dodaje znacznik"), format!(", {z} adds a marker")));
            }
            pokaz_dymek(app, "Nagrywam film", &opis, crate::powiadomienie::Znak::Nagrywa, false);
        }
        Zdarzenie::FilmKoniec(powod) => {
            let (tytul, opis) = match powod {
                Some(p) => ("Film zakończony".to_string(), wybierz(format!("Powód: {p}. Zapisuję plik…"), format!("Reason: {p}. Saving the file…"))),
                None => ("Koniec filmu".to_string(), "Zapisuję plik…".to_string()),
            };
            pokaz_dymek(app, &tytul, &opis, crate::powiadomienie::Znak::Ok, false);
        }
        Zdarzenie::FilmZapisany { plik, sekundy, czesci } => {
            let czesci_slowo = t("części");
            let opis = if czesci > 1 { format!("{}, {czesci_slowo}: {czesci}", dlugosc_slowami(sekundy)) } else { dlugosc_slowami(sekundy) };
            // Plik to pierwsza część filmu — długość na kadrze bierzemy z całości
            pokaz_dymek_klipu(app, &plik, "Film zapisany", &opis, Dymek::Film { sekundy, czesci: czesci > 1 }, cfg.dzwiek_zapisu);
            let _ = app.emit("film-zapisany", plik);
        }
        Zdarzenie::FilmOdzyskany { plik, sekundy, czesci } => {
            let nazwa = plik.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let opis = if czesci > 1 { wybierz(format!("{nazwa} (i {} kolejne części)", czesci - 1), format!("{nazwa} (and {} more parts)", czesci - 1)) } else { nazwa };
            let dl = dlugosc_slowami(sekundy);
            pokaz_dymek(app, &wybierz(format!("Odzyskano przerwany film ({dl})"), format!("Recovered an interrupted film ({dl})")), &opis, crate::powiadomienie::Znak::Ok, true);
            let _ = app.emit("film-zapisany", plik);
        }
        Zdarzenie::Znacznik(Some((nr, sekundy))) => {
            let (m, s) = (sekundy / 60, sekundy % 60);
            pokaz_dymek(
                app,
                &wybierz(format!("Znacznik {nr}"), format!("Marker {nr}")),
                &format!("{m}:{s:02}"),
                crate::powiadomienie::Znak::Ok,
                false,
            );
        }
        Zdarzenie::Znacznik(None) => {
            let opis = if cfg.skrot_filmu.is_empty() {
                "Znaczniki działają w trakcie filmu — zacznij go w oknie Clipeona".to_string()
            } else {
                wybierz(
                    format!("Znaczniki działają w trakcie filmu — zacznij go skrótem {}", cfg.skrot_filmu),
                    format!("Markers work during a film — start one with {}", cfg.skrot_filmu),
                )
            };
            pokaz_dymek(app, "Nie nagrywasz filmu", &opis, crate::powiadomienie::Znak::Uwaga, false);
        }
        Zdarzenie::FilmZmniejszony { plik, przed, po } => {
            let gb = |b: u64| format!("{:.1} GB", b as f64 / 1e9).replace('.', ",");
            let nazwa = plik.file_name().unwrap_or_default().to_string_lossy().into_owned();
            pokaz_dymek(app, &format!("{}: {} → {}", t("Film zmniejszony"), gb(przed), gb(po)), &nazwa, crate::powiadomienie::Znak::Ok, false);
            let _ = app.emit("film-zmniejszony", plik);
        }
        Zdarzenie::FilmNiezmniejszony(e) => {
            pokaz_dymek(app, "Film został w pełnej jakości", &wybierz(format!("Nie udało się go zmniejszyć: {e}"), format!("Couldn't shrink it: {e}")), crate::powiadomienie::Znak::Uwaga, false);
            let _ = app.emit("film-blad", format!("Film został w pełnej jakości: {e}"));
        }
        Zdarzenie::BladFilmu(e) => {
            if cfg.dzwiek_zapisu {
                crate::dzwiek::zagraj_blad();
            }
            pokaz_dymek(app, "Nie udało się nagrać filmu", &e, crate::powiadomienie::Znak::Blad, false);
            let _ = app.emit("film-blad", e);
        }
    }
}

/// Dymek u góry na środku nagrywanego monitora (w trybie Gra i Pulpit) — patrz powiadomienie.rs.
/// `trwaly` = wisi do naprawy problemu, a kliknięcie otwiera okno Clipeona.
fn pokaz_dymek(app: &AppHandle, tytul: &str, opis: &str, znak: crate::powiadomienie::Znak, trwaly: bool) {
    let klik: Option<Box<dyn FnOnce() + Send>> = if trwaly {
        let app = app.clone();
        Some(Box::new(move || pokaz_okno(&app, "klipy")))
    } else {
        None
    };
    pokaz_dymek_z_klikiem(app, tytul, opis, znak, trwaly, klik);
}

/// Windows zablokował ffmpeg (Smart App Control itp.): dymek wisi, a kliknięcie otwiera instrukcję,
/// bo sam Clipeon nic tu nie poradzi. `trwaly` jak w `pokaz_dymek` (alarm wisi, błąd zapisu znika sam).
fn pokaz_dymek_blokady(app: &AppHandle, tytul: &str, opis: &str, trwaly: bool) {
    let klik: Box<dyn FnOnce() + Send> = Box::new(|| crate::aktualizacje::otworz(crate::ffmpeg::POMOC_BLOKADY));
    pokaz_dymek_z_klikiem(app, tytul, opis, crate::powiadomienie::Znak::Blad, trwaly, Some(klik));
}

/// Dymek z własną akcją po kliknięciu (`klik` = None: kliknięcia przechodzą do gry).
fn pokaz_dymek_z_klikiem(app: &AppHandle, tytul: &str, opis: &str, znak: crate::powiadomienie::Znak, trwaly: bool, klik: Option<Box<dyn FnOnce() + Send>>) {
    crate::powiadomienie::zamow();
    let Some(miejsce) = miejsce_dymka(app) else { return };
    let (tytul, opis) = (t(tytul), t(opis));
    std::thread::spawn(move || crate::powiadomienie::pokaz(miejsce, &tytul, &opis, znak, trwaly, klik, None));
}

/// Najdłużej, ile dymek po zapisie czeka na kadr z pliku; potem pokazuje się bez niego.
const CZEKANIE_NA_KADR: std::time::Duration = std::time::Duration::from_millis(2500);

/// Co pokazuje dymek po zapisie.
enum Dymek {
    /// Klip: długość i (na drogach przez RAM) kadr z chwili skrótu — wtedy dymek nie czyta pliku
    Klip(crate::rdzen::ZapisanyKlip),
    /// Film: długość całości (plik to tylko pierwsza część) i czy ma kilka części
    Film { sekundy: f64, czesci: bool },
}

/// Dymek po zapisie klipu albo filmu: kadr, tytuł i długość. Kadr klipu jest zwykle gotowy w pamięci;
/// inaczej ffmpeg wyciąga go z pliku. `zapas` to opis na wypadek, gdyby kadru nie było.
fn pokaz_dymek_klipu(app: &AppHandle, plik: &std::path::Path, tytul: &str, zapas: &str, dymek: Dymek, dzwiek: bool) {
    let zagraj = move || {
        if dzwiek {
            crate::dzwiek::zagraj();
        }
    };
    let zamowienie = crate::powiadomienie::zamow();
    let Some(miejsce) = miejsce_dymka(app) else { return zagraj() };
    let (plik, tytul, zapas, app) = (plik.to_path_buf(), t(tytul), t(zapas), app.clone());
    std::thread::spawn(move || {
        let (szer, wys) = crate::powiadomienie::rozmiar_kadru(miejsce.skala);
        let z_pamieci = match &dymek {
            Dymek::Klip(k) => k.kadr.as_ref().and_then(|mini| {
                let mut piksele = Vec::new();
                crate::rysunek_dymka::zmniejsz(mini, crate::rysunek_dymka::MINIATURA, (szer as u32, wys as u32), &mut piksele);
                (!piksele.is_empty()).then(|| (crate::rysunek_dymka::piksele(&piksele), k.sekundy))
            }),
            Dymek::Film { .. } => None,
        };
        let kadr = z_pamieci.or_else(|| klipy::kadr_dymka(&plik, szer, wys, CZEKANIE_NA_KADR));
        // Dźwięk razem z dymkiem (także gdy dymek okaże się nieaktualny — plik i tak jest zapisany)
        zagraj();
        let od = match &dymek {
            Dymek::Klip(k) => Some(k.od),
            Dymek::Film { .. } => None,
        };
        let film = match dymek {
            Dymek::Film { sekundy, czesci } => Some((sekundy, czesci)),
            Dymek::Klip(_) => None,
        };
        // W czasie wyciągania kadru przyszedł nowszy dymek (kolejny zapis, błąd) — ten jest już nieaktualny
        if !crate::powiadomienie::aktualny(zamowienie) {
            return;
        }
        // Kliknięcie w dymek otwiera ten klip w edytorze Clipeona
        let klik: Box<dyn FnOnce() + Send> = {
            let plik = plik.clone();
            Box::new(move || otworz_klip_z_dymka(&app, plik, film.is_some()))
        };
        // Czas do pokazania dymka (pokaz() wraca dopiero, gdy dymek zniknie — do 1.6.1 dziennik doliczał
        // te ok. 2,5 s wyświetlania i „Dymek klipu 3 s po skrócie” znaczył naprawdę ok. 0,6 s)
        if let Some(od) = od {
            crate::dziennik::info(&format!("Dymek klipu {:.2} s po skrócie", od.elapsed().as_secs_f64()));
        }
        let Some((piksele, sekundy)) = kadr else {
            return crate::powiadomienie::pokaz(miejsce, &tytul, &zapas, crate::powiadomienie::Znak::Ok, false, Some(klik), None);
        };
        // Obok tytułu sama długość (filmu — całości, bo plik to tylko pierwsza część)
        let dlugosc = crate::powiadomienie::czas(film.map_or(sekundy, |(s, _)| s));
        let kadr = crate::powiadomienie::Kadr { piksele, szer, wys };
        crate::powiadomienie::pokaz(miejsce, &tytul, &dlugosc, crate::powiadomienie::Znak::Ok, false, Some(klik), Some(kadr));
    });
}

/// Klip z klikniętego dymka „Klip zapisany” — okno zabiera go komendą `klip_do_otwarcia`
/// (przy starcie, gdy okno dopiero powstaje, albo po zdarzeniu „otworz-klip”).
static KLIP_Z_DYMKA: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

fn otworz_klip_z_dymka(app: &AppHandle, plik: std::path::PathBuf, film: bool) {
    if let Ok(mut k) = KLIP_Z_DYMKA.lock() {
        *k = Some(plik);
    }
    pokaz_okno(app, if film { "filmy" } else { "klipy" });
    let _ = app.emit("otworz-klip", ());
}

#[tauri::command]
fn klip_do_otwarcia() -> Option<std::path::PathBuf> {
    KLIP_Z_DYMKA.lock().ok()?.take()
}

/// Nagrywany monitor (albo główny, gdy tamtego nie ma) — dymki stają u góry na jego środku.
fn miejsce_dymka(app: &AppHandle) -> Option<crate::powiadomienie::Miejsce> {
    let cfg = app.try_state::<Rdzen>().map(|r| r.config()).unwrap_or_default();
    let monitor = cfg.aktywny_monitor().0;
    let m = app
        .available_monitors()
        .ok()
        .and_then(|l| l.into_iter().find(|m| !monitor.is_empty() && m.name().is_some_and(|n| *n == monitor)))
        .or_else(|| app.primary_monitor().ok().flatten())?;
    Some(crate::powiadomienie::Miejsce {
        lewa: m.position().x,
        prawa: m.position().x + m.size().width as i32,
        gora: m.position().y,
        skala: m.scale_factor() as f32,
    })
}

// ---------- Komendy dla okna ----------

/// Asynchronicznie: zwykła komenda działa w wątku okna, a przy starcie rdzeń trzyma blokadę stanu,
/// dopóki nie uruchomi nagrywania — okno stało wtedy zamrożone.
#[tauri::command]
async fn stan(app: AppHandle) -> Result<Stan, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Rdzen>().stan()).await.map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct Ustawienia {
    cfg: Config,
    autostart: bool,
    enkodery: Vec<(String, String)>,
    /// Formaty filmu do wyboru: (wartość, opis) — mniejsze tylko, gdy karta je umie
    formaty_filmu: Vec<(String, String)>,
    wersja: &'static str,
    repozytorium: &'static str,
    /// Czy komenda głosowa ma nauczoną frazę
    glos_nauczona: bool,
}

/// Sprawdza aktualizacje i pokazuje wynik w oknie i menu zasobnika. `w_tle` = sprawdzenie
/// automatyczne: wtedy o nowej wersji przypomina też dymek z „Aktualizuj” i „×” (raz dziennie).
async fn sprawdz_aktualizacje_teraz(app: &AppHandle, w_tle: bool) -> Result<Option<crate::aktualizacje::Wydanie>, String> {
    let h = app.clone();
    let wynik = crate::aktualizacje::sprawdz(app, move || przed_instalacja(&h)).await;
    match &wynik {
        Ok(Some(w)) => {
            crate::dziennik::info(&format!("Dostępna aktualizacja {}", w.wersja));
            if let Some(m) = app.try_state::<PozycjeMenu>() {
                let _ = m.aktualizacja.set_text(tekst_aktualizacji(&w.wersja));
            }
            let _ = app.emit("aktualizacja", w);
            // Raz dziennie dymek z przyciskiem: „Aktualizuj” instaluje od razu, „×” odkłada do jutra
            if w_tle && !app.state::<crate::aktualizacje::Stan>().trwa() && crate::aktualizacje::przypomniec_dzisiaj() {
                przypomnij_o_aktualizacji(app, &w.wersja);
            }
        }
        Ok(None) => {
            if let Some(m) = app.try_state::<PozycjeMenu>() {
                let _ = m.aktualizacja.set_text(t("Sprawdź aktualizacje"));
            }
            let _ = app.emit("aktualizacja", None::<crate::aktualizacje::Wydanie>);
        }
        Err(e) => crate::dziennik::blad(e),
    }
    wynik
}

/// Dymek „Nowa wersja …” z przyciskiem „Aktualizuj” i „×” (wisi 30 s albo do kliknięcia).
fn przypomnij_o_aktualizacji(app: &AppHandle, wersja: &str) {
    crate::powiadomienie::zamow();
    let Some(miejsce) = miejsce_dymka(app) else { return };
    let tytul = wybierz(format!("Nowa wersja {wersja}"), format!("New version {wersja}"));
    let przycisk = t("Aktualizuj");
    let a = app.clone();
    let klik: Box<dyn FnOnce(crate::powiadomienie::Wybor) + Send> = Box::new(move |wybor| match wybor {
        crate::powiadomienie::Wybor::Przycisk => {
            crate::dziennik::info("Aktualizacja z dymka przypomnienia");
            tauri::async_runtime::spawn(async move {
                let _ = zainstaluj_aktualizacje_teraz(&a).await;
            });
        }
        crate::powiadomienie::Wybor::Zamknij => crate::dziennik::info("Przypomnienie o aktualizacji odłożone do jutra"),
        crate::powiadomienie::Wybor::Karta => pokaz_okno(&a, "klipy"),
    });
    std::thread::spawn(move || crate::powiadomienie::pokaz_z_przyciskiem(miejsce, &tytul, "", &przycisk, 30.0, klik));
}

/// Pobiera i instaluje znalezioną wersję; menu zasobnika pokazuje, co się dzieje.
async fn zainstaluj_aktualizacje_teraz(app: &AppHandle) -> Result<(), String> {
    if let Some(m) = app.try_state::<PozycjeMenu>() {
        let _ = m.aktualizacja.set_text(t("Pobieranie aktualizacji…"));
        let _ = m.aktualizacja.set_enabled(false);
    }
    let wynik = crate::aktualizacje::zainstaluj(app).await;
    // Tu dochodzimy tylko po błędzie (udana instalacja zamyka program)
    if let Err(e) = &wynik {
        crate::dziennik::blad(e);
        if let Some(m) = app.try_state::<PozycjeMenu>() {
            let tekst = match app.state::<crate::aktualizacje::Stan>().znaleziona() {
                Some(w) => tekst_aktualizacji(&w.wersja),
                None => t("Sprawdź aktualizacje"),
            };
            let _ = m.aktualizacja.set_text(tekst);
            let _ = m.aktualizacja.set_enabled(true);
        }
        pokaz_dymek(app, "Aktualizacja się nie udała", e, crate::powiadomienie::Znak::Blad, false);
    }
    wynik
}

/// Tuż przed uruchomieniem instalatora: zatrzymujemy nagrywanie, żeby ffmpeg zwolnił swoje pliki.
fn przed_instalacja(app: &AppHandle) {
    crate::dziennik::info("Zamykanie Clipeona na czas instalacji aktualizacji");
    crate::odzyskiwanie::przed_aktualizacja();
    if let Some(r) = app.try_state::<Rdzen>() {
        r.zakoncz();
    }
    std::thread::sleep(std::time::Duration::from_millis(800));
}

/// Asynchronicznie: przy pierwszym wywołaniu wykrywanie enkoderów może potrwać sekundę-dwie.
#[tauri::command]
async fn ustawienia(app: AppHandle) -> Result<Ustawienia, String> {
    tauri::async_runtime::spawn_blocking(move || Ustawienia {
        cfg: app.state::<Rdzen>().config(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        enkodery: crate::enkodery::do_ustawien(),
        formaty_filmu: crate::film::formaty(),
        wersja: crate::aktualizacje::WERSJA,
        repozytorium: crate::aktualizacje::REPOZYTORIUM,
        glos_nauczona: crate::glos::nauczona(),
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn zapisz_ustawienia(app: AppHandle, rdzen: State<'_, Rdzen>, mut cfg: Config, autostart: bool) -> Result<(), String> {
    let folder = cfg.folder_klipow.clone();
    // Flaga „ikona już ustawiona” należy do rdzenia, nie do okna (okno mogło mieć starą wartość)
    let stary = rdzen.config();
    cfg.ikona_ustawiona = stary.ikona_ustawiona;
    let zmiana_ikony = cfg.ikona_przy_zegarze != stary.ikona_przy_zegarze;
    let widoczna = cfg.ikona_przy_zegarze;
    // Tryb i grę wybiera się na pasku / w zasobniku (okno ustawień mogło mieć stare)
    cfg.tryb = stary.tryb.clone();
    cfg.gra = stary.gra.clone();
    cfg.gra_nazwa = stary.gra_nazwa.clone();
    crate::jezyk::ustaw(&cfg.jezyk);
    rdzen.zmien_config(cfg)?;
    if zmiana_ikony {
        ustaw_ikone(&app, &rdzen, widoczna);
    }
    pozwol_na_folder(&app, &folder);
    if let Some(m) = app.try_state::<PozycjeMenu>() {
        let cfg = rdzen.config();
        let _ = m.zapisz.set_text(tekst_zapisu(&cfg));
        let _ = m.film.set_text(tekst_filmu(&cfg, false));
        // Zmiana języka: reszta menu też od razu
        for (pozycja, tekst) in [
            (&m.log, "Pokaż dziennik zdarzeń"),
            (&m.folder, "Otwórz folder klipów"),
            (&m.biblioteka, "Biblioteka…"),
            (&m.ustawienia, "Ustawienia…"),
            (&m.zamknij, "Zamknij"),
        ] {
            let _ = pozycja.set_text(t(tekst));
        }
        let _ = m.aktualizacja.set_text(match app.state::<crate::aktualizacje::Stan>().znaleziona() {
            Some(w) => tekst_aktualizacji(&w.wersja),
            None => t("Sprawdź aktualizacje"),
        });
        let _ = m.tryb_gra.set_text(t("Tryb: Gra"));
        let _ = m.tryb_pulpit.set_text(t("Tryb: Pulpit"));
    }
    let a = app.autolaunch();
    let wynik = if autostart { a.enable() } else { a.disable() };
    wynik.map_err(|e| format!("Ustawienia zapisane, ale nie udało się zmienić autostartu: {e}"))
}

/// Czy zapis ustawień z okna zacznie nagrywanie od nowa (ostatnie sekundy z bufora przepadną).
#[tauri::command]
fn zmienia_nagrywanie(rdzen: State<'_, Rdzen>, cfg: Config) -> bool {
    rdzen.zmienia_nagrywanie(&cfg)
}

#[tauri::command]
async fn wybierz_folder(app: AppHandle) -> Option<String> {
    app.dialog().file().set_title("Folder klipów").blocking_pick_folder().map(|f| f.to_string())
}

/// Błąd w oknie (skrypt, tłumaczenie) — do dziennika, bo w oknie nikt nie widzi konsoli.
#[tauri::command]
fn blad_okna(opis: String) {
    crate::dziennik::blad(&format!("Okno: {}", opis.chars().take(500).collect::<String>()));
}

/// W tle: zwykła komenda działa w wątku okna, a czekanie na blokadę stanu rdzenia zamrażałoby okno.
#[tauri::command]
async fn zapisz_klip(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || app.state::<Rdzen>().zapisz_klip()).await;
}

#[tauri::command]
fn przelacz_pauze(rdzen: State<'_, Rdzen>) {
    rdzen.przelacz_pauze();
}

/// Zaczyna albo kończy długie nagrywanie (film).
#[tauri::command]
async fn przelacz_film(app: AppHandle) {
    // W tle: start zakłada pliki na dysku, a okno ma reagować
    let _ = tauri::async_runtime::spawn_blocking(move || app.state::<Rdzen>().przelacz_film()).await;
}

/// Okno ustawia nowy skrót: na ten czas skróty Clipeona nie działają (true), potem wracają (false).
#[tauri::command]
async fn wstrzymaj_skroty(app: AppHandle, wstrzymaj: bool) {
    let _ = tauri::async_runtime::spawn_blocking(move || app.state::<Rdzen>().wstrzymaj_skroty(wstrzymaj)).await;
}

/// Asynchronicznie i bez głównej blokady rdzenia: klipy pojawiają się od razu po starcie,
/// a nie dopiero wtedy, gdy nagrywanie się uruchomi.
#[tauri::command]
async fn klipy(app: AppHandle) -> Result<Vec<klipy::Klip>, String> {
    tauri::async_runtime::spawn_blocking(move || klipy::lista(&app.state::<Rdzen>().folder_klipow()))
        .await
        .map_err(|e| e.to_string())
}

/// Miniatura dla okna: obrazek jako data URL (bez protokołu asset:, którego zakres dla folderu
/// miniatur działał zawodnie — część plików dostawała 403) i długość klipu.
#[derive(Serialize)]
struct MiniaturaOkna {
    obraz: String,
    dlugosc: f64,
    /// Gra albo program z metadanych klipu (pusta, gdy klip jej nie ma)
    gra: String,
}

#[tauri::command]
async fn miniatura(app: AppHandle, sciezka: PathBuf) -> Result<MiniaturaOkna, String> {
    let folder = app.state::<Rdzen>().folder_klipow();
    let klip = klipy::sprawdz_sciezke(&folder, &sciezka)?;
    tauri::async_runtime::spawn_blocking(move || {
        use base64::Engine as _;
        let m = klipy::miniatura(&klip)?;
        let bajty = std::fs::read(&m.obraz).map_err(|e| format!("Nie mogę odczytać miniatury: {e}"))?;
        let obraz = format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(bajty));
        Ok(MiniaturaOkna { obraz, dlugosc: m.dlugosc, gra: m.gra })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Ikona gry/programu do kafelka klipu (data URL z PNG); None, gdy Clipeon jej nie zapisał.
#[tauri::command]
async fn ikona_programu(nazwa: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        use base64::Engine as _;
        // Gra bez zapisanej ikony (stary klip): szukamy jej w działających programach i skrótach
        let plik = klipy::ikona_programu(&nazwa).or_else(|| klipy::poszukaj_ikony(&nazwa))?;
        let bajty = std::fs::read(plik).ok()?;
        Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bajty)))
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
fn pokaz_w_folderze(rdzen: State<'_, Rdzen>, sciezka: PathBuf) -> Result<(), String> {
    let klip = klipy::sprawdz_wynik(&rdzen.config().folder_klipow, &sciezka)?;
    klipy::pokaz_w_eksploratorze(&klip, true);
    Ok(())
}

/// Klip do schowka jako plik: Ctrl+V w Discordzie (albo w Eksploratorze) wkleja sam plik.
#[tauri::command]
fn kopiuj_klip(rdzen: State<'_, Rdzen>, sciezka: PathBuf) -> Result<(), String> {
    let klip = klipy::sprawdz_wynik(&rdzen.config().folder_klipow, &sciezka)?;
    crate::schowek::kopiuj_plik(&klip)
}

#[tauri::command]
fn usun_klip(rdzen: State<'_, Rdzen>, sciezka: PathBuf) -> Result<(), String> {
    let klip = klipy::sprawdz_sciezke(&rdzen.config().folder_klipow, &sciezka)?;
    klipy::usun(&klip)
}

/// „Zmień nazwę” w bibliotece; zwraca nową ścieżkę klipu.
#[tauri::command]
fn zmien_nazwe_klipu(rdzen: State<'_, Rdzen>, sciezka: PathBuf, nazwa: String) -> Result<PathBuf, String> {
    let klip = klipy::sprawdz_sciezke(&rdzen.config().folder_klipow, &sciezka)?;
    klipy::zmien_nazwe(&klip, &nazwa)
}

/// Gwiazdka przy klipie: ulubione klipy da się odfiltrować, a sprzątanie ich nie rusza.
#[tauri::command]
fn ustaw_ulubiony(rdzen: State<'_, Rdzen>, sciezka: PathBuf, ulubiony: bool) -> Result<(), String> {
    let klip = klipy::sprawdz_sciezke(&rdzen.config().folder_klipow, &sciezka)?;
    crate::ulubione::ustaw(&klip, ulubiony)
}

/// Przycięcie i/lub kompresja klipu. Postęp idzie zdarzeniem "postep" (0..1).
#[tauri::command]
async fn eksportuj(app: AppHandle, sciezka: PathBuf, zlecenie: crate::edycja::Zlecenie) -> Result<crate::edycja::Wynik, String> {
    let cfg = app.state::<Rdzen>().config();
    let klip = klipy::sprawdz_sciezke(&cfg.folder_klipow, &sciezka)?;
    let podpis = cfg.podpis_w_pliku;
    let wynik = tauri::async_runtime::spawn_blocking(move || {
        let postep = |u: f64| {
            let _ = app.emit("postep", u);
        };
        // Wynik edycji zawsze w H.264 — odtworzy go każdy komunikator i przeglądarka
        let enkoder = crate::enkodery::do_eksportu();
        crate::edycja::eksportuj(&klip, &zlecenie, enkoder, podpis, &postep)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(wynik)
}

/// Przeciąganie klipu jako prawdziwego pliku do innych aplikacji (Discord, Eksplorator, przeglądarka).
/// Okno wywołuje to na początku przeciągania; dalej prowadzi system (OLE drag & drop).
#[tauri::command]
fn przeciagnij(okno: tauri::WebviewWindow, rdzen: State<'_, Rdzen>, sciezka: PathBuf) -> Result<(), String> {
    let klip = klipy::sprawdz_wynik(&rdzen.config().folder_klipow, &sciezka)?;
    let obraz = klipy::obraz_przeciagania(&klip)
        .map(drag::Image::File)
        .unwrap_or_else(|| drag::Image::Raw(include_bytes!("../icons/icon.png").to_vec()));
    let (o, app) = (okno.clone(), okno.app_handle().clone());
    okno.run_on_main_thread(move || {
        #[cfg(any(windows, target_os = "macos"))]
        let wynik = drag::start_drag(&o, drag::DragItem::Files(vec![klip]), obraz, move |wynik, _| {
            let opis = match wynik {
                drag::DragResult::Dropped => "upuszczono",
                drag::DragResult::Cancel => "anulowano",
            };
            println!("Przeciąganie klipu: {opis}");
            let _ = app.emit("przeciaganie-koniec", opis);
        }, Default::default());
        // Inne systemy (tylko sprawdzanie kompilacji): bez przeciągania
        #[cfg(not(any(windows, target_os = "macos")))]
        let wynik: Result<(), String> = {
            let _ = (&o, klip, obraz, app);
            Err("przeciąganie działa tylko na Windows i macOS".into())
        };
        if let Err(e) = wynik {
            crate::dziennik::blad(&format!("Nie udało się rozpocząć przeciągania: {e}"));
        }
    })
    .map_err(|e| e.to_string())
}

/// Długość i liczba ścieżek dźwięku (do suwaków głośności w edytorze).
#[tauri::command]
async fn info_klipu(app: AppHandle, sciezka: PathBuf) -> Result<klipy::Info, String> {
    let folder = app.state::<Rdzen>().config().folder_klipow;
    let klip = klipy::sprawdz_sciezke(&folder, &sciezka)?;
    tauri::async_runtime::spawn_blocking(move || klipy::info(&klip)).await.map_err(|e| e.to_string())?
}

/// Jedna ścieżka dźwięku klipu (plik M4A w bajtach) do podglądu głośności na żywo w edytorze.
/// Bajty zamiast adresu `asset:`: okno robi z nich adres `blob:` z tego samego źródła, więc Web Audio
/// może zmieniać ich głośność (z adresu z innego źródła dostałby ciszę).
#[tauri::command]
async fn dzwiek_podgladu(app: AppHandle, sciezka: PathBuf, nr: u32) -> Result<tauri::ipc::Response, String> {
    let folder = app.state::<Rdzen>().config().folder_klipow;
    let klip = klipy::sprawdz_sciezke(&folder, &sciezka)?;
    let dane = tauri::async_runtime::spawn_blocking(move || klipy::dzwiek_podgladu(&klip, nr))
        .await
        .map_err(|e| e.to_string())??;
    Ok(tauri::ipc::Response::new(dane))
}

/// Wykres głośności jednej ścieżki dźwięku (wartości 0–255) do ścieżek dźwięku w edytorze.
#[tauri::command]
async fn fala_dzwieku(app: AppHandle, sciezka: PathBuf, nr: u32, kubelki: usize) -> Result<Vec<u8>, String> {
    let folder = app.state::<Rdzen>().config().folder_klipow;
    let klip = klipy::sprawdz_sciezke(&folder, &sciezka)?;
    tauri::async_runtime::spawn_blocking(move || klipy::fala(&klip, nr, kubelki)).await.map_err(|e| e.to_string())?
}

/// Migracja z wersji 1.0 (nazwa „Clipper”): stary wpis autostartu wskazuje na stary program —
/// usuwamy go i, jeśli był włączony, włączamy autostart Clipeona.
#[cfg(windows)]
fn przenies_autostart_z_clippera(app: &AppHandle) {
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let Ok(klucz) = windows_registry::CURRENT_USER.options().read().write().open(RUN) else { return };
    if klucz.get_string("Clipper").is_err() {
        return;
    }
    let _ = klucz.remove_value("Clipper");
    match app.autolaunch().enable() {
        Ok(()) => crate::dziennik::info("Przeniesiono autostart z Clippera 1.0 na Clipeona"),
        Err(e) => crate::dziennik::blad(&format!("Nie udało się przenieść autostartu: {e}")),
    }
}

/// Nauka komendy głosowej: czeka (do 8 s), aż użytkownik powie frazę. Po trzeciej próbce fraza działa.
#[tauri::command]
async fn glos_probka(od_nowa: bool) -> Result<crate::glos::Nauka, String> {
    tauri::async_runtime::spawn_blocking(move || crate::glos::nagraj_probke(od_nowa)).await.map_err(|e| e.to_string())?
}

/// Komenda głosowa: zapomnij nauczoną frazę.
#[tauri::command]
fn glos_usun() {
    crate::glos::usun();
}

/// Podłączone mikrofony do wyboru w ustawieniach.
#[tauri::command]
async fn mikrofony() -> Vec<crate::audio::Mikrofon> {
    tauri::async_runtime::spawn_blocking(crate::audio::mikrofony).await.unwrap_or_default()
}

/// Programy, które można wybrać na pasku jako nagrywaną grę (plus ta wybrana wcześniej, gdy teraz nie działa).
#[tauri::command]
fn gry(rdzen: State<'_, Rdzen>) -> Vec<crate::gra::Gra> {
    let cfg = rdzen.config();
    let mut lista = crate::gra::lista();
    if !cfg.gra.is_empty() && !lista.iter().any(|g| crate::gra::ten_sam(&g.proces, &cfg.gra)) {
        lista.insert(
            0,
            crate::gra::Gra {
                nazwa: if cfg.gra_nazwa.is_empty() { cfg.gra.clone() } else { cfg.gra_nazwa.clone() },
                proces: cfg.gra,
                sciezka: String::new(),
            },
        );
    }
    lista
}

/// Monitory do wyboru w ustawieniach i na pasku (z rozdzielczością, odświeżaniem i HDR).
#[tauri::command]
fn monitory() -> Vec<crate::wideo::InfoMonitora> {
    crate::wideo::monitory()
}

/// Przełącznik „Gra | Pulpit” i wybór ekranu na pasku (None = bez zmiany).
#[tauri::command]
fn ustaw_tryb(rdzen: State<'_, Rdzen>, tryb: Option<String>, monitor: Option<String>) -> Result<(), String> {
    rdzen.ustaw_tryb(tryb, monitor)
}

/// Wybór gry na pasku (pusty proces = automatycznie, co jest na wierzchu).
#[tauri::command]
async fn ustaw_gre(app: AppHandle, proces: String, nazwa: String) {
    // W tle: start nagrywania po wyborze może chwilę trwać, a okno ma reagować
    let _ = tauri::async_runtime::spawn_blocking(move || app.state::<Rdzen>().ustaw_gre(proces, nazwa)).await;
}

/// Tekst „Kopiuj diagnostykę” do zgłoszenia błędu (bez ścieżek do klipów i bez danych z sieci).
#[tauri::command]
fn diagnostyka(rdzen: State<'_, Rdzen>) -> String {
    rdzen.diagnostyka()
}

/// Znalezione nowsze wydanie (okno pyta o nie przy otwarciu).
#[tauri::command]
fn aktualizacja(stan: State<'_, crate::aktualizacje::Stan>) -> Option<crate::aktualizacje::Wydanie> {
    stan.znaleziona()
}

/// Ręczne sprawdzenie z ustawień.
#[tauri::command]
async fn sprawdz_aktualizacje(app: AppHandle) -> Result<Option<crate::aktualizacje::Wydanie>, String> {
    sprawdz_aktualizacje_teraz(&app, false).await
}

/// Przycisk „Aktualizuj”: pobranie, sprawdzenie podpisu, instalacja i ponowne uruchomienie.
#[tauri::command]
async fn zainstaluj_aktualizacje(app: AppHandle) -> Result<(), String> {
    zainstaluj_aktualizacje_teraz(&app).await
}

#[tauri::command]
fn otworz_repozytorium() {
    crate::aktualizacje::otworz(crate::aktualizacje::REPOZYTORIUM);
}

/// Przycisk „Wesprzyj na Ko-fi”: strona Ko-fi w domyślnej przeglądarce (nic z Ko-fi nie ładuje się w oknie).
#[tauri::command]
fn otworz_wsparcie() {
    crate::aktualizacje::otworz(crate::aktualizacje::WSPARCIE);
}

/// Uruchamia nagrywanie od nowa (przycisk „Spróbuj ponownie”).
#[tauri::command]
fn uruchom_ponownie(rdzen: State<'_, Rdzen>) {
    crate::dziennik::info("Ponowne uruchomienie nagrywania na prośbę użytkownika");
    rdzen.uruchom();
}

/// Pokazuje plik dziennika w Eksploratorze.
#[tauri::command]
fn otworz_log() {
    let plik = crate::dziennik::plik();
    if plik.is_file() {
        klipy::pokaz_w_eksploratorze(&plik, true);
    } else {
        let _ = std::fs::create_dir_all(crate::dziennik::folder());
        klipy::pokaz_w_eksploratorze(&crate::dziennik::folder(), false);
    }
}

#[tauri::command]
fn otworz_folder(rdzen: State<'_, Rdzen>) {
    let folder = rdzen.config().folder_klipow;
    let _ = std::fs::create_dir_all(&folder);
    klipy::pokaz_w_eksploratorze(&folder, false);
}

// ---------- Start ----------

pub fn uruchom() {
    crate::dziennik::przechwytuj_awarie();
    let po_awarii = crate::odzyskiwanie::przy_starcie();
    crate::dziennik::info(&format!("Start Clipeona {}", crate::aktualizacje::WERSJA));
    // Windows nie spowalnia Clipeona w tle (oszczędzanie energii zaniżało tempo przechwytywania)
    #[cfg(windows)]
    crate::ffmpeg::bez_dlawienia(unsafe { windows::Win32::System::Threading::GetCurrentProcess() });
    let budowa = tauri::Builder::default();
    // macOS: globalne skróty przez wtyczkę (na Windows RegisterHotKey w skrot.rs)
    #[cfg(target_os = "macos")]
    let budowa = budowa.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    budowa
        // Druga kopia programu tylko pokazuje okno pierwszej (skrót i enkoder są jedne)
        .plugin(tauri_plugin_single_instance::init(|app, _, _| pokaz_okno(app, "klipy")))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        // Okno zamknięte w trakcie ustawiania skrótu nie może zostawić skrótów wyłączonych
        .on_window_event(|okno, e| {
            if let tauri::WindowEvent::Destroyed = e
                && let Some(r) = okno.app_handle().try_state::<Rdzen>()
            {
                let r = r.inner().clone();
                std::thread::spawn(move || r.wstrzymaj_skroty(false));
            }
        })
        .invoke_handler(tauri::generate_handler![
            stan,
            klip_do_otwarcia,
            ustawienia,
            mikrofony,
            glos_probka,
            glos_usun,
            gry,
            zapisz_ustawienia,
            wybierz_folder,
            zapisz_klip,
            przelacz_pauze,
            przelacz_film,
            wstrzymaj_skroty,
            klipy,
            miniatura,
            ikona_programu,
            pokaz_w_folderze,
            kopiuj_klip,
            usun_klip,
            zmien_nazwe_klipu,
            ustaw_ulubiony,
            zmienia_nagrywanie,
            otworz_folder,
            eksportuj,
            przeciagnij,
            info_klipu,
            dzwiek_podgladu,
            fala_dzwieku,
            monitory,
            ustaw_tryb,
            ustaw_gre,
            diagnostyka,
            uruchom_ponownie,
            otworz_log,
            aktualizacja,
            sprawdz_aktualizacje,
            zainstaluj_aktualizacje,
            otworz_repozytorium,
            otworz_wsparcie,
            blad_okna
        ])
        .setup(move |app| {
            // macOS: program żyje na pasku menu (jak przy zegarze na Windows), bez ikony w Docku
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            #[cfg(target_os = "macos")]
            {
                crate::skrot::ustaw_aplikacje(app.handle().clone());
                // Zgoda na nagrywanie ekranu: przy pierwszym starcie macOS pokazuje prośbę, potem odsyła do
                // Ustawień systemowych (rdzeń pokaże wtedy instrukcję w oknie)
                if !crate::sck::jest_zgoda() {
                    crate::dziennik::info("macOS: brak zgody na nagrywanie ekranu — proszę o nią");
                    crate::sck::popros_o_zgode();
                }
            }
            let (cfg, blad_cfg) = match Config::wczytaj() {
                Ok(c) => (c, None),
                Err(e) => (Config::default(), Some(e)),
            };
            crate::jezyk::ustaw(&cfg.jezyk);

            // Menu zasobnika
            let stan = MenuItem::with_id(app, "stan", t("○ Uruchamiam nagrywanie…"), false, None::<&str>)?;
            let zapisz = MenuItem::with_id(app, "zapisz", tekst_zapisu(&cfg), true, None::<&str>)?;
            let log = MenuItem::with_id(app, "log", t("Pokaż dziennik zdarzeń"), true, None::<&str>)?;
            let aktualizacja = MenuItem::with_id(app, "aktualizacja", t("Sprawdź aktualizacje"), true, None::<&str>)?;
            let pauza = MenuItem::with_id(app, "pauza", t("Wstrzymaj nagrywanie"), true, None::<&str>)?;
            let film = MenuItem::with_id(app, "film", tekst_filmu(&cfg, false), true, None::<&str>)?;
            let tryb_gra = CheckMenuItem::with_id(app, "tryb_gra", t("Tryb: Gra"), true, !cfg.pulpit(), None::<&str>)?;
            let tryb_pulpit = CheckMenuItem::with_id(app, "tryb_pulpit", t("Tryb: Pulpit"), true, cfg.pulpit(), None::<&str>)?;
            let folder = MenuItem::with_id(app, "folder", t("Otwórz folder klipów"), true, None::<&str>)?;
            let biblioteka = MenuItem::with_id(app, "biblioteka", t("Biblioteka…"), true, None::<&str>)?;
            let ustawienia = MenuItem::with_id(app, "ustawienia", t("Ustawienia…"), true, None::<&str>)?;
            let zamknij = MenuItem::with_id(app, "zamknij", t("Zamknij"), true, None::<&str>)?;
            let sep = || PredefinedMenuItem::separator(app);
            let menu = Menu::with_items(
                app,
                &[&stan, &sep()?, &zapisz, &film, &pauza, &tryb_gra, &tryb_pulpit, &sep()?, &folder, &biblioteka, &ustawienia, &log, &aktualizacja, &sep()?, &zamknij],
            )?;
            app.manage(PozycjeMenu { stan, aktualizacja, zapisz, log, folder, biblioteka, ustawienia, zamknij, pauza, film, tryb_gra, tryb_pulpit });
            app.manage(crate::aktualizacje::Stan::default());

            TrayIconBuilder::with_id(ID_ZASOBNIKA)
                .icon(ikona::ikona(ikona::ZIELONY))
                .tooltip("Clipeon")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| {
                    let rdzen = app.state::<Rdzen>();
                    match e.id().as_ref() {
                        "zapisz" => rdzen.zapisz_klip(),
                        "pauza" => rdzen.przelacz_pauze(),
                        "film" => {
                            let r = rdzen.inner().clone();
                            std::thread::spawn(move || r.przelacz_film());
                        }
                        "tryb_gra" | "tryb_pulpit" => {
                            let tryb = if e.id().as_ref() == "tryb_pulpit" { "pulpit" } else { "gra" };
                            if let Err(b) = rdzen.ustaw_tryb(Some(tryb.into()), None) {
                                crate::dziennik::blad(&b);
                            }
                            // Pole wyboru przełącza się samo przy kliknięciu — poprawiamy je według stanu
                            pokaz_stan(app, &rdzen.stan());
                        }
                        "folder" => klipy::pokaz_w_eksploratorze(&rdzen.config().folder_klipow, false),
                        "biblioteka" => pokaz_okno(app, "klipy"),
                        "ustawienia" => pokaz_okno(app, "ustawienia"),
                        "log" => otworz_log(),
                        "aktualizacja" => {
                            let stan = app.state::<crate::aktualizacje::Stan>();
                            let app = app.clone();
                            if stan.trwa() {
                                // Pozycja jest wtedy wyłączona; na wszelki wypadek nic nie robimy
                            } else if stan.znaleziona().is_some() {
                                tauri::async_runtime::spawn(async move {
                                    let _ = zainstaluj_aktualizacje_teraz(&app).await;
                                });
                            } else {
                                // Ręczne sprawdzenie; wynik pokazujemy dymkiem
                                tauri::async_runtime::spawn(async move {
                                    let (tytul, opis) = match sprawdz_aktualizacje_teraz(&app, false).await {
                                        Ok(Some(w)) => (
                                            format!("Dostępna wersja {}", w.wersja),
                                            "Kliknij ikonę prawym przyciskiem → „Aktualizuj”".to_string(),
                                        ),
                                        Ok(None) => ("Masz najnowszą wersję".to_string(), format!("Clipeon {}", crate::aktualizacje::WERSJA)),
                                        Err(e) => ("Nie udało się sprawdzić".to_string(), e),
                                    };
                                    pokaz_dymek(&app, &tytul, &opis, crate::powiadomienie::Znak::Ok, false);
                                });
                            }
                        }
                        // Trwający film najpierw zapisujemy do końca (w tle, żeby menu nie zamarzło)
                        "zamknij" => {
                            let (r, app) = (rdzen.inner().clone(), app.clone());
                            std::thread::spawn(move || {
                                r.zakoncz();
                                app.exit(0);
                            });
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        pokaz_okno(tray.app_handle(), "klipy");
                    }
                })
                .build(app)?;

            // Okno może czytać klipy i miniatury przez protokół asset:
            pozwol_na_folder(app.handle(), &cfg.folder_klipow);

            let uchwyt = app.handle().clone();
            let rdzen = Rdzen::nowy(cfg, move |z| obsluz_zdarzenie(&uchwyt, z));
            app.manage(rdzen.clone());
            // Komenda głosowa: przed `uruchom`, które ją włącza według ustawień
            let r = rdzen.clone();
            crate::glos::uruchom(move || r.zapisz_klip());
            rdzen.uruchom();
            rdzen.uruchom_straznika();
            if po_awarii {
                rdzen.uwaga("Clipeon wrócił po awarii", "Nagrywanie znów działa. Szczegóły są w dzienniku zdarzeń");
            }
            std::thread::spawn(klipy::usun_stara_pamiec_podreczna);
            // Pełna lista enkoderów do ustawień — w tle, po starcie nagrywania
            std::thread::spawn(crate::enkodery::dostepne);

            // Aktualizacje: chwilę po starcie, potem co 6 godzin (jeśli włączone w ustawieniach);
            // przypomnienie dymkiem najwyżej raz dziennie (aktualizacje::przypomniec_dzisiaj)
            let h = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(10));
                loop {
                    if h.state::<Rdzen>().config().sprawdzaj_aktualizacje {
                        let _ = tauri::async_runtime::block_on(sprawdz_aktualizacje_teraz(&h, true));
                    }
                    std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
                }
            });
            if crate::config::PRZENIESIONO.load(std::sync::atomic::Ordering::SeqCst) {
                #[cfg(windows)]
                przenies_autostart_z_clippera(app.handle());
            }
            // Raz (przy pierwszym starcie) wyciągamy ikonę z ukrytych przy zegarze; jeśli użytkownik
            // potem schowa ją w Windows, już tego nie zmieniamy
            let c = rdzen.config();
            if c.ikona_przy_zegarze && !c.ikona_ustawiona {
                ustaw_ikone(app.handle(), &rdzen, true);
            }
            // Filmy przerwane awarią: lista teraz (zanim zacznie się nowy film), składanie w tle
            let przerwane = crate::film::przerwane(&c.folder_klipow);
            // Sprzątanie folderu przy starcie i potem co godzinę (jeśli włączone w ustawieniach)
            let r = rdzen.clone();
            std::thread::spawn(move || {
                r.odzyskaj_filmy(przerwane);
                loop {
                    let c = r.config();
                    // Pliki tymczasowe filmów, których nie dało się złożyć ani odzyskać (starsze niż 3 dni)
                    crate::film::usun_resztki(&c.folder_klipow);
                    // Pliki przygotowane do przeciągnięcia z edytora (starsze niż doba)
                    klipy::sprzataj_przeciagane();
                    crate::sprzatanie::usun_resztki(&c.folder_klipow);
                    crate::sprzatanie::sprzataj(&c.folder_klipow, c.sprzatanie_dni, c.sprzatanie_gb);
                    std::thread::sleep(std::time::Duration::from_secs(3600));
                }
            });
            if let Some(e) = blad_cfg {
                rdzen.blad_configu(e);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Nie udało się uruchomić Clipeona")
        .run(|_, e| {
            // Zamknięcie okna nie kończy programu — nagrywanie działa dalej w zasobniku
            if let RunEvent::ExitRequested { api, code: None, .. } = e {
                api.prevent_exit();
            }
        });
}
