// Konfiguracja z %APPDATA%\Clipeon\config.toml.
// Jeśli pliku nie ma, tworzymy go z wartościami domyślnymi.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Ile ostatnich sekund trzymać w pamięci
    pub bufor_sekundy: u32,
    /// Stała liczba klatek na sekundę nagrania
    pub fps: u32,
    /// Bitrate wideo w Mb/s (VBR)
    pub bitrate_mbps: u32,
    /// Enkoder wideo („auto” albo nazwa z enkodery::KANDYDACI)
    pub enkoder: String,
    /// Nagrywanie dźwięku systemowego (to, co słychać w głośnikach)
    pub dzwiek_systemowy: bool,
    /// Dźwięk gry osobno od reszty komputera (Discord, muzyka): dwie ścieżki „Gra” i „Discord i reszta”
    /// zamiast jednej. Działa od Windows 10 2004; na starszym jedna ścieżka jak dawniej
    pub dzwiek_osobno: bool,
    /// Nagrywanie mikrofonu (domieszanego do dźwięku systemowego przy zapisie)
    pub mikrofon: bool,
    /// Folder, do którego trafiają klipy
    pub folder_klipow: PathBuf,
    /// Skrót zapisu klipu, np. "Alt+F10", "Ctrl+Shift+S"
    pub skrot: String,
    /// Skrót, który zaczyna i kończy długie nagrywanie (film); pusty = bez skrótu
    pub skrot_filmu: String,
    /// Skrót znacznika w trwającym filmie (do skoku w edytorze); pusty = bez skrótu
    pub skrot_znacznika: String,
    /// Język okna i dymków: "pl" albo "en" (przy pierwszym uruchomieniu taki jak Windows)
    pub jezyk: String,
    /// Nagrywaj tylko grę: gdy na wierzchu jest coś innego (Alt+Tab do Discorda, przeglądarki), obraz
    /// zatrzymuje się na ostatniej klatce gry. Nie dotyczy trybu „Pulpit”.
    pub tylko_gra: bool,
    /// W jakim formacie film zostaje na dysku: "bez_zmian" albo mniejszy plik ("hevc", "av1")
    pub format_filmu: String,
    /// Animowane tło okna (znaki ASCII i smuga za ruchem myszki)
    pub animowane_tlo: bool,
    /// Napis „Clipeon” w oknie z cząsteczek (wyłączone = zwykły biały napis); nazwa pola z czasów kolorowej zorzy
    pub kolorowy_napis: bool,
    /// Ikona w zasobniku zawsze widoczna przy zegarze (a nie w ukrytych ikonach pod ^)
    pub ikona_przy_zegarze: bool,
    /// Czy Clipeon już raz ustawił widoczność ikony (później decyduje użytkownik w Windows)
    pub ikona_ustawiona: bool,
    /// Dźwięk po zapisie klipu
    pub dzwiek_zapisu: bool,
    /// Dymek w prawym górnym rogu ekranu po zapisie klipu
    pub powiadomienie_zapisu: bool,
    /// Znak „Clipped with Clipeon <wersja>” w metadanych klipów i filmów (pole „Komentarze” we właściwościach pliku)
    pub podpis_w_pliku: bool,
    /// Sprzątanie: klipy starsze niż tyle dni idą do Kosza (0 = wyłączone)
    pub sprzatanie_dni: u32,
    /// Sprzątanie: folder klipów nie większy niż tyle GB (0 = wyłączone)
    pub sprzatanie_gb: u32,
    /// Sprawdzanie przy starcie i raz na dobę, czy na GitHubie jest nowsza wersja
    pub sprawdzaj_aktualizacje: bool,
    /// Nagrywany monitor w trybie gry (nazwa urządzenia, np. \\.\DISPLAY2); pusty = główny
    pub monitor: String,
    /// Stały identyfikator tego monitora (nazwa DISPLAYn potrafi się zmienić po aktualizacji
    /// sterownika albo przełożeniu kabla); uzupełniany przez Clipeona przy zapisie ustawień
    pub monitor_id: String,
    /// Tryb nagrywania: "gra" albo "pulpit"
    pub tryb: String,
    /// Monitor w trybie pulpitu (jak `monitor`)
    pub monitor_pulpitu: String,
    pub monitor_pulpitu_id: String,
    /// Klatki na sekundę w trybie pulpitu
    pub fps_pulpitu: u32,
    /// Bitrate w trybie pulpitu (Mb/s)
    pub bitrate_pulpitu_mbps: u32,
    /// Metoda przechwytywania: "auto", "dda" (Desktop Duplication), "gfx" (Windows Graphics Capture),
    /// "dda-ram" (Desktop Duplication w Clipeonie, obraz przez RAM — bez ramki, sam wraca po utracie obrazu),
    /// "potok" (tryb zgodności: obraz przez pamięć RAM, jak w wersjach do 1.2)
    pub metoda_przechwytywania: String,
    /// Mikrofon do nagrywania: identyfikator urządzenia (pusty = domyślny systemowy)
    pub mikrofon_urzadzenie: String,
    /// Gra do nagrywania: nazwa pliku programu, np. „Cyberpunk2077.exe”
    /// (pusta = nagrywaj zawsze, bez względu na to, co jest na wierzchu)
    pub gra: String,
    /// Komenda głosowa: powiedziana fraza (nauczona w ustawieniach) zapisuje klip. Słucha nagrywanego mikrofonu
    pub glos: bool,
    /// Czułość komendy głosowej: 1 = mniej pomyłek, 2 = zwykła, 3 = łatwiej rozpoznaje
    pub glos_czulosc: u32,
    /// Ładna nazwa wybranej gry (żeby pokazać „Czekam na …”, zanim gra wystartuje)
    pub gra_nazwa: String,
}

pub const TRYB_GRA: &str = "gra";
pub const TRYB_PULPIT: &str = "pulpit";
pub const METODY: &[&str] = &["auto", "dda", "dda-ram", "gfx", "potok"];
pub const JEZYKI: &[&str] = &["pl", "en"];

impl Default for Config {
    fn default() -> Self {
        Self {
            bufor_sekundy: 30,
            fps: 60,
            bitrate_mbps: 20,
            enkoder: crate::enkodery::AUTO.into(),
            dzwiek_systemowy: true,
            dzwiek_osobno: true,
            mikrofon: true,
            folder_klipow: crate::system::domyslny_folder_klipow(),
            skrot: "Alt+F10".into(),
            skrot_filmu: "Alt+F9".into(),
            skrot_znacznika: "Alt+F8".into(),
            jezyk: crate::jezyk::systemowy().into(),
            tylko_gra: false,
            format_filmu: crate::film::BEZ_ZMIAN.into(),
            animowane_tlo: true,
            kolorowy_napis: true,
            ikona_przy_zegarze: true,
            ikona_ustawiona: false,
            dzwiek_zapisu: true,
            powiadomienie_zapisu: true,
            podpis_w_pliku: true,
            sprzatanie_dni: 0,
            sprzatanie_gb: 0,
            monitor: String::new(),
            monitor_id: String::new(),
            tryb: TRYB_GRA.into(),
            monitor_pulpitu: String::new(),
            monitor_pulpitu_id: String::new(),
            fps_pulpitu: 30,
            bitrate_pulpitu_mbps: 12,
            metoda_przechwytywania: "auto".into(),
            mikrofon_urzadzenie: String::new(),
            gra: String::new(),
            gra_nazwa: String::new(),
            glos: false,
            glos_czulosc: 2,
            sprawdzaj_aktualizacje: true,
        }
    }
}

/// Czy przy tym starcie przeniesiono ustawienia z Clippera 1.0 (wtedy też autostart trzeba przenieść).
pub static PRZENIESIONO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Config {
    pub fn pulpit(&self) -> bool {
        self.tryb == TRYB_PULPIT
    }

    /// Czy obraz ma się zatrzymywać, gdy na wierzchu nie ma gry (w trybie „Pulpit” nagrywamy wszystko).
    pub fn tylko_gra(&self) -> bool {
        self.tylko_gra && !self.pulpit()
    }

    /// Gra, na którą czeka nagrywanie (nazwa pliku programu). W trybie Pulpit zawsze pusta:
    /// pulpit nagrywa się bez względu na grę, a wybór gry zostaje zapamiętany na powrót do trybu Gra.
    pub fn wybrana_gra(&self) -> &str {
        if self.pulpit() { "" } else { &self.gra }
    }

    /// Monitor nagrywany w bieżącym trybie: (nazwa urządzenia, stały identyfikator).
    pub fn aktywny_monitor(&self) -> (&str, &str) {
        if self.pulpit() {
            (&self.monitor_pulpitu, &self.monitor_pulpitu_id)
        } else {
            (&self.monitor, &self.monitor_id)
        }
    }

    pub fn aktywne_fps(&self) -> u32 {
        if self.pulpit() { self.fps_pulpitu } else { self.fps }
    }

    pub fn aktywny_bitrate(&self) -> u32 {
        if self.pulpit() { self.bitrate_pulpitu_mbps } else { self.bitrate_mbps }
    }

    /// Czy nowe ustawienia zmieniają to, co i jak się nagrywa (obraz, jakość, dźwięk) — wtedy nagrywanie
    /// zaczyna się od nowa. Reszta (folder, dźwięk zapisu, dymek, skróty, długość bufora, wygląd…) działa
    /// bez restartu, a ostatnie sekundy w buforze zostają.
    pub fn zmienia_nagrywanie(&self, nowy: &Config) -> bool {
        (self.fps, self.bitrate_mbps, self.fps_pulpitu, self.bitrate_pulpitu_mbps) != (nowy.fps, nowy.bitrate_mbps, nowy.fps_pulpitu, nowy.bitrate_pulpitu_mbps)
            || (&self.enkoder, &self.metoda_przechwytywania, &self.monitor, &self.monitor_pulpitu)
                != (&nowy.enkoder, &nowy.metoda_przechwytywania, &nowy.monitor, &nowy.monitor_pulpitu)
            || (self.dzwiek_systemowy, self.dzwiek_osobno, self.mikrofon, self.tylko_gra) != (nowy.dzwiek_systemowy, nowy.dzwiek_osobno, nowy.mikrofon, nowy.tylko_gra)
            || (&self.mikrofon_urzadzenie, &self.tryb, &self.gra) != (&nowy.mikrofon_urzadzenie, &nowy.tryb, &nowy.gra)
    }

    fn sciezka() -> Result<PathBuf, String> {
        let appdata = std::env::var_os("APPDATA").ok_or("Brak zmiennej APPDATA")?;
        Ok(PathBuf::from(appdata).join("Clipeon").join("config.toml"))
    }

    /// Wczytuje config (albo tworzy domyślny). Błąd składni pliku jest zgłaszany, a nie ignorowany.
    pub fn wczytaj() -> Result<Self, String> {
        let sciezka = Self::sciezka()?;
        Self::przenies_z_clippera(&sciezka);
        if !sciezka.exists() {
            let domyslny = Config::default();
            domyslny.zapisz()?;
            println!("Utworzono domyślny config: {}", sciezka.display());
            return Ok(domyslny);
        }
        let tekst = std::fs::read_to_string(&sciezka).map_err(|e| format!("Nie mogę odczytać {}: {e}", sciezka.display()))?;
        let mut cfg: Config = toml::from_str(&tekst).map_err(|e| format!("Błąd w {}: {e}", sciezka.display()))?;
        // Pierwsze uruchomienie z językiem (config sprzed 1.5.0 albo "auto" z wersji testowej): język z Windows
        if !JEZYKI.contains(&cfg.jezyk.as_str()) || !tekst.lines().any(|l| l.trim_start().starts_with("jezyk")) {
            if !JEZYKI.contains(&cfg.jezyk.as_str()) {
                cfg.jezyk = crate::jezyk::systemowy().into();
            }
            if let Err(e) = cfg.zapisz() {
                crate::dziennik::blad(&format!("Nie udało się zapisać języka w ustawieniach: {e}"));
            }
        }
        // Nazwa gry zapisana przez wersję sprzed 1.6.2 mogła mieć w środku NUL-e (psuły zapis klipów)
        cfg.gra_nazwa = crate::ffmpeg::czysta_nazwa(&cfg.gra_nazwa);
        cfg.sprawdz().map_err(|e| format!("Błąd w {}: {e}", sciezka.display()))?;
        println!("Config: {}", sciezka.display());
        Ok(cfg)
    }

    /// Migracja z wersji 1.0 (nazwa „Clipper”): ustawienia z %APPDATA%\Clipper trafiają do
    /// %APPDATA%\Clipeon. Folder klipów zostaje taki, jaki był (klipów nie ruszamy).
    /// Ikonę przy zegarze trzeba wyciągnąć jeszcze raz, bo Windows pamięta ją po ścieżce programu.
    fn przenies_z_clippera(nowa: &std::path::Path) {
        if nowa.exists() {
            return;
        }
        let Some(appdata) = std::env::var_os("APPDATA") else { return };
        let stara = PathBuf::from(appdata).join("Clipper").join("config.toml");
        let Ok(tekst) = std::fs::read_to_string(&stara) else { return };
        let Ok(mut cfg) = toml::from_str::<Config>(&tekst) else { return };
        cfg.ikona_ustawiona = false;
        match cfg.zapisz() {
            Ok(()) => {
                PRZENIESIONO.store(true, std::sync::atomic::Ordering::SeqCst);
                crate::dziennik::info("Przeniesiono ustawienia z Clippera 1.0 do Clipeona")
            }
            Err(e) => crate::dziennik::blad(&format!("Nie udało się przenieść ustawień z Clippera: {e}")),
        }
    }

    pub fn zapisz(&self) -> Result<(), String> {
        let sciezka = Self::sciezka()?;
        std::fs::create_dir_all(sciezka.parent().unwrap()).map_err(|e| format!("Nie mogę utworzyć folderu configu: {e}"))?;
        let tekst = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&sciezka, tekst).map_err(|e| format!("Nie mogę zapisać {}: {e}", sciezka.display()))
    }

    /// Sprawdza zakresy wartości (dane mogą przyjść z pliku albo z okna ustawień).
    pub fn sprawdz(&self) -> Result<(), String> {
        if !(5..=600).contains(&self.bufor_sekundy) {
            return Err("Długość bufora musi wynosić od 5 do 600 s".into());
        }
        if !(10..=240).contains(&self.fps) || !(10..=240).contains(&self.fps_pulpitu) {
            return Err("FPS musi wynosić od 10 do 240".into());
        }
        if !(1..=200).contains(&self.bitrate_mbps) || !(1..=200).contains(&self.bitrate_pulpitu_mbps) {
            return Err("Bitrate musi wynosić od 1 do 200 Mb/s".into());
        }
        if self.tryb != TRYB_GRA && self.tryb != TRYB_PULPIT {
            return Err(format!("Nieznany tryb \"{}\"", self.tryb));
        }
        if !METODY.contains(&self.metoda_przechwytywania.as_str()) {
            return Err(format!("Nieznana metoda przechwytywania \"{}\"", self.metoda_przechwytywania));
        }
        if !crate::enkodery::poprawna_nazwa(&self.enkoder) {
            return Err(format!("Nieznany enkoder \"{}\"", self.enkoder));
        }
        if !self.folder_klipow.is_absolute() {
            return Err("Folder klipów musi być pełną ścieżką".into());
        }
        if self.sprzatanie_dni > 3650 || self.sprzatanie_gb > 100_000 {
            return Err("Nieprawidłowe ustawienia sprzątania".into());
        }
        if !crate::film::poprawny_format(&self.format_filmu) {
            return Err(format!("Nieznany format filmu \"{}\"", self.format_filmu));
        }
        let klip = crate::skrot::parsuj(&self.skrot)?;
        let klawisze = |s: &str| -> Result<Option<(u32, u32)>, String> {
            if s.is_empty() {
                return Ok(None);
            }
            let k = crate::skrot::parsuj(s)?;
            Ok(Some((k.0.0, k.1)))
        };
        let klip = Some((klip.0.0, klip.1));
        let film = klawisze(&self.skrot_filmu)?;
        let znacznik = klawisze(&self.skrot_znacznika)?;
        if film.is_some() && film == klip {
            return Err("Skrót filmu musi być inny niż skrót klipu".into());
        }
        if znacznik.is_some() && (znacznik == klip || znacznik == film) {
            return Err("Skrót znacznika musi być inny niż skróty klipu i filmu".into());
        }
        if !JEZYKI.contains(&self.jezyk.as_str()) {
            return Err(format!("Nieznany język \"{}\"", self.jezyk));
        }
        if !(1..=3).contains(&self.glos_czulosc) {
            return Err("Czułość komendy głosowej musi wynosić od 1 do 3".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod testy {
    use super::{Config, TRYB_PULPIT};

    #[test]
    fn restart_tylko_przy_zmianie_nagrywania() {
        let stary = Config::default();
        let zmien = |f: fn(&mut Config)| {
            let mut c = stary.clone();
            f(&mut c);
            stary.zmienia_nagrywanie(&c)
        };
        // Bez restartu: bufor zostaje
        assert!(!zmien(|c| c.bufor_sekundy = 90));
        assert!(!zmien(|c| c.folder_klipow = "D:/Klipy".into()));
        assert!(!zmien(|c| c.skrot = "Alt+F11".into()));
        assert!(!zmien(|c| c.podpis_w_pliku = false));
        assert!(!zmien(|c| c.powiadomienie_zapisu = false));
        assert!(!zmien(|c| c.glos = true));
        // Z restartem: inny obraz, jakość albo dźwięk
        assert!(zmien(|c| c.fps = 120));
        assert!(zmien(|c| c.bitrate_mbps += 5));
        assert!(zmien(|c| c.mikrofon = !c.mikrofon));
        assert!(zmien(|c| c.metoda_przechwytywania = "potok".into()));
        assert!(zmien(|c| c.monitor = "DISPLAY2".into()));
    }

    #[test]
    fn pulpit_nie_czeka_na_gre() {
        let mut c = Config { gra: "fcadefbneo.exe".into(), ..Config::default() };
        assert_eq!(c.wybrana_gra(), "fcadefbneo.exe");
        c.tryb = TRYB_PULPIT.into();
        assert_eq!(c.wybrana_gra(), "");
        // Wybór gry zostaje na powrót do trybu Gra
        assert_eq!(c.gra, "fcadefbneo.exe");
    }

    #[test]
    fn skrot_filmu() {
        let mut c = Config { folder_klipow: std::env::temp_dir().join("Klipy"), ..Config::default() };
        assert!(c.sprawdz().is_ok());
        // Ten sam skrót dla klipu i filmu nie przejdzie (także zapisany inaczej)
        c.skrot_filmu = "alt + f10".into();
        assert!(c.sprawdz().is_err());
        // Pusty = film tylko z okna
        c.skrot_filmu = String::new();
        assert!(c.sprawdz().is_ok());
        c.skrot_filmu = "Ctrl+Shift+R".into();
        assert!(c.sprawdz().is_ok());
    }

    #[test]
    fn skrot_znacznika() {
        let mut c = Config { folder_klipow: std::env::temp_dir().join("Klipy"), ..Config::default() };
        assert_eq!(c.skrot_znacznika, "Alt+F8");
        // Znacznik nie może zająć skrótu klipu ani filmu
        c.skrot_znacznika = "Alt+F10".into();
        assert!(c.sprawdz().is_err());
        c.skrot_znacznika = "alt+f9".into();
        assert!(c.sprawdz().is_err());
        c.skrot_znacznika = String::new();
        assert!(c.sprawdz().is_ok());
        // Bez skrótu filmu znacznik dalej nie może być skrótem klipu
        c.skrot_filmu = String::new();
        c.skrot_znacznika = "Alt+F10".into();
        assert!(c.sprawdz().is_err());
    }

    #[test]
    fn jezyk_tylko_polski_albo_angielski() {
        let mut c = Config { folder_klipow: std::env::temp_dir().join("Klipy"), ..Config::default() };
        c.jezyk = "en".into();
        assert!(c.sprawdz().is_ok());
        c.jezyk = "de".into();
        assert!(c.sprawdz().is_err());
    }
}
