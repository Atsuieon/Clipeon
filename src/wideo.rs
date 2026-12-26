// Wideo: przechwytywanie ekranu -> enkoder (H.264 / HEVC / AV1) -> zakodowane klatki w buforze RAM.
// Cztery drogi przechwytywania (od najlżejszej):
// - Dda: ffmpeg sam przechwytuje ekran przez Desktop Duplication (`ddagrab`); obraz zostaje na karcie
//   aż do enkodera — prawie bez pracy procesora. Wymaga, żeby monitor i enkoder były na tej samej karcie.
// - Gfx: ffmpeg przechwytuje przez Windows.Graphics.Capture (`gfxcapture`) na karcie enkodera — działa
//   też, gdy monitor jest podłączony do innej karty (laptopy z dwiema kartami).
// - DdaRam: Desktop Duplication prowadzone przez Clipeona (dda.rs), obraz do ffmpeg przez RAM — bez żółtej
//   ramki i bez restartu, gdy Windows na chwilę odbierze obraz.
// - Potok: tryb zgodności, jak w wersjach do 1.2: Clipeon przechwytuje ekran (windows-capture), kopiuje
//   klatki do RAM i wysyła je potokiem do ffmpeg. Działa z każdym enkoderem, ale kosztuje procesor.
// Którą drogę wybrać, decyduje `kolejnosc_drog`; rdzeń przechodzi na następną, gdy poprzednia zawiedzie.
use crate::Zablokuj;
use crate::bufor::{Pakiet, WspolnyBufor, teraz_100ns};
use crate::config::Config;
use crate::enkodery::{self, Kodek};
use std::io::{Read, Write};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Blad = Box<dyn std::error::Error + Send + Sync>;

// Przechwytywanie ekranu i lista monitorów zależą od systemu; reszta (kodowanie, bufor, drogi) jest wspólna.
#[cfg(windows)]
#[path = "wideo_windows.rs"]
mod ekran;
#[cfg(not(windows))]
#[path = "macos/wideo_ekran.rs"]
mod ekran;
pub use ekran::{etykieta_ekranu, monitor_wrocil, monitory, trwaly_id};
use ekran::{Monitor, Sterowanie, mozliwosci_przechwytywania, uruchom_przechwyt, znajdz_monitor};

/// Opóźnienie przechwytywania i kodowania w ffmpeg (w klatkach): o tyle wcześniej niż przyjście
/// pierwszego pakietu zaczyna się obraz (ważne dla zgodności obrazu z dźwiękiem).
const OPOZNIENIE_KLATEK: i64 = 2;

// ---------- Drogi przechwytywania ----------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Droga {
    Dda,
    Gfx,
    /// Desktop Duplication prowadzone przez Clipeona (dda.rs), obraz do ffmpeg przez RAM. Bez żółtej
    /// ramki i bez restartu, gdy Windows na chwilę odbierze obraz (sam go odzyskuje).
    DdaRam,
    Potok,
}

impl Droga {
    pub fn nazwa(self) -> &'static str {
        match self {
            Droga::Dda => "dda",
            Droga::Gfx => "gfx",
            Droga::DdaRam => "dda-ram",
            Droga::Potok => "potok",
        }
    }

    pub fn z_nazwy(n: &str) -> Option<Droga> {
        [Droga::Dda, Droga::Gfx, Droga::DdaRam, Droga::Potok].into_iter().find(|d| d.nazwa() == n)
    }

    pub fn opis(self) -> &'static str {
        match self {
            Droga::Dda => "Desktop Duplication (obraz zostaje na karcie)",
            Droga::Gfx => "Windows Graphics Capture (obraz zostaje na karcie)",
            Droga::DdaRam => "Desktop Duplication w Clipeonie (obraz przez pamięć RAM)",
            Droga::Potok => "tryb zgodności (obraz przez pamięć RAM)",
        }
    }

    /// Druga droga przez RAM: zastępstwo, gdy ta daje całkiem czarny obraz (Windows Graphics Capture
    /// i Desktop Duplication to osobne mechanizmy Windows — gdy jeden oddaje puste klatki, drugi zwykle nie).
    pub fn zapasowa(self) -> Option<Droga> {
        match self {
            Droga::Potok => Some(Droga::DdaRam),
            Droga::DdaRam => Some(Droga::Potok),
            Droga::Dda | Droga::Gfx => None,
        }
    }

    /// Czy przechwytuje ffmpeg (a nie Clipeon).
    pub fn w_ffmpeg(self) -> bool {
        matches!(self, Droga::Dda | Droga::Gfx)
    }

    /// Czy obraz idzie do ffmpeg przez stdin (przechwytuje Clipeon).
    fn przez_ram(self) -> bool {
        !self.w_ffmpeg()
    }

    /// Czy przy tej drodze Windows rysuje wokół ekranu żółtą ramkę. Desktop Duplication nie rysuje jej
    /// nigdy; pozostałe drogi korzystają z Windows Graphics Capture, w którym ramkę da się wyłączyć
    /// dopiero od Windows 11.
    pub fn z_ramka(self) -> bool {
        matches!(self, Droga::Gfx | Droga::Potok) && !mozliwosci_przechwytywania().bez_ramki
    }
}

/// Wszystko, od czego zależy kolejność dróg (wydzielone, żeby dało się to przetestować).
#[derive(Clone, Copy, Debug)]
pub struct Warunki<'a> {
    /// Ustawienie: "auto", "dda", "gfx" albo "potok"
    pub metoda: &'a str,
    /// Enkoder przyjmuje tekstury D3D11 (AMF, NVENC)
    pub enkoder_tekstury: bool,
    /// Monitor jest podłączony do tej samej karty, na której koduje enkoder
    pub ta_sama_karta: bool,
    /// Wiadomo, na której karcie koduje enkoder
    pub karta_enkodera: bool,
    /// Obraz trzeba zmniejszyć (ddagrab nie umie skalować)
    pub skalowanie: bool,
    pub filtr_dda: bool,
    pub filtr_gfx: bool,
    /// Windows umie wyłączyć żółtą ramkę Windows Graphics Capture (Windows 11)
    pub bez_ramki: bool,
    /// Wiadomo, do którego wyjścia karty podłączony jest monitor (warunek Desktop Duplication)
    pub wyjscie: bool,
}

/// Drogi do wypróbowania, od najlepszej. Potok jest zawsze na końcu — działa wszędzie.
/// DDA przez RAM (dowolny enkoder) idzie przed drogami z żółtą ramką, czyli na Windows 10 zaraz po DDA;
/// na Windows 11 Windows Graphics Capture nie ma ramki, więc tam nie jest potrzebna.
pub fn kolejnosc_drog(w: &Warunki) -> Vec<Droga> {
    let dda = w.enkoder_tekstury && w.filtr_dda && w.ta_sama_karta && !w.skalowanie;
    let gfx = w.enkoder_tekstury && w.filtr_gfx && w.karta_enkodera;
    let dda_ram = w.wyjscie;
    let mut l = Vec::new();
    match w.metoda {
        "potok" => {}
        "gfx" => {
            if gfx {
                l.push(Droga::Gfx);
            }
        }
        "dda" => {
            if dda {
                l.push(Droga::Dda);
            }
            if dda_ram {
                l.push(Droga::DdaRam);
            }
        }
        "dda-ram" => {
            if dda_ram {
                l.push(Droga::DdaRam);
            }
        }
        _ => {
            if dda {
                l.push(Droga::Dda);
            }
            if dda_ram && !w.bez_ramki {
                l.push(Droga::DdaRam);
            }
            if gfx {
                l.push(Droga::Gfx);
            }
        }
    }
    l.push(Droga::Potok);
    l
}

// ---------- Statystyki (do dziennika co minutę) ----------

#[derive(Default)]
pub struct Statystyki {
    /// Klatki z ekranu przyjęte do kodowania (Potok)
    pub przechwycone: AtomicU64,
    /// Klatki z ekranu odrzucone, bo przyszły szybciej niż nasze FPS (Potok, starszy Windows)
    pub pominiete: AtomicU64,
    /// Takty, w których ekran się nie zmienił i powtórzyliśmy klatkę (Potok)
    pub powtorzone: AtomicU64,
    /// Takty spóźnione o ponad klatkę (Potok) albo pakiety spóźnione względem zegara (ffmpeg)
    pub spoznione: AtomicU64,
    /// Zakodowane klatki odebrane z enkodera
    pub pakiety: AtomicU64,
    pub bajty: AtomicU64,
    /// Ile razy wątek taktujący sprawdził jasność wysyłanego obrazu (0 = droga bez sprawdzania albo za wcześnie)
    pub sprawdzenia_obrazu: AtomicU64,
    /// Od ilu milisekund wysyłany obraz jest bez przerwy całkiem czarny (0 = coś na nim widać)
    pub czarny_ms: AtomicU64,
    /// Mała kopia ostatnio wysłanej klatki (BGRA, `rysunek_dymka::MINIATURA`), odświeżana przy sprawdzaniu
    /// jasności — dymek „Klip zapisany” ma kadr od razu, bez wyciągania go z pliku. Tylko drogi przez RAM.
    pub kadr: Mutex<Option<Vec<u8>>>,
}

/// Co widać w nagrywanym obrazie (sprawdza wątek taktujący dróg przez RAM).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Obraz {
    /// Jeszcze nie sprawdzony albo droga w ffmpeg (obraz nie przechodzi przez Clipeona)
    Nieznany,
    /// Na obrazie coś widać
    Widac,
    /// Obraz jest całkiem czarny od tylu czasu
    Czarny(Duration),
}

/// Dolicza do licznika statystyk (kolejność bez znaczenia — to tylko liczby do dziennika).
fn dolicz(licznik: &AtomicU64, ile: u64) {
    licznik.fetch_add(ile, Ordering::Relaxed);
}

impl Statystyki {
    /// Co widać w obrazie według ostatniego sprawdzenia.
    pub fn obraz(&self) -> Obraz {
        if self.sprawdzenia_obrazu.load(Ordering::Relaxed) == 0 {
            return Obraz::Nieznany;
        }
        match self.czarny_ms.load(Ordering::Relaxed) {
            0 => Obraz::Widac,
            ms => Obraz::Czarny(Duration::from_millis(ms)),
        }
    }

    /// Wartości liczników (do policzenia różnic co minutę).
    pub fn odczyt(&self) -> [u64; 6] {
        [&self.przechwycone, &self.pominiete, &self.powtorzone, &self.spoznione, &self.pakiety, &self.bajty]
            .map(|a| a.load(Ordering::Relaxed))
    }
}

// ---------- Monitory ----------

/// Monitor do wyboru w oknie.
#[derive(Clone, serde::Serialize)]
pub struct InfoMonitora {
    /// Nazwa urządzenia, np. \\.\DISPLAY2
    pub id: String,
    /// Numer z nazwy urządzenia (DISPLAY2 -> 2)
    pub numer: u32,
    pub nazwa: String,
    pub szerokosc: u32,
    pub wysokosc: u32,
    pub hz: u32,
    pub glowny: bool,
    pub hdr: bool,
    /// Pełny opis do list: „LC24RG50 — 1920×1080, 60 Hz (główny)”
    pub opis: String,
}

/// Numer z nazwy urządzenia: \\.\DISPLAY12 -> 12.
pub fn numer_monitora(nazwa_urzadzenia: &str) -> u32 {
    let cyfry: String = nazwa_urzadzenia.chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    cyfry.chars().rev().collect::<String>().parse().unwrap_or(0)
}

// ---------- Parametry kodowania ----------

/// Bitrate dopasowany do rozdzielczości: ustawienie dotyczy 1080p, przy większym ekranie potrzeba
/// więcej danych na ten sam poziom ostrości (skala ~ pikseli^0,75, jak w zaleceniach YouTube/OBS).
pub fn bitrate_dla(mbps: u32, w: u32, h: u32) -> u32 {
    let skala = (w as f64 * h as f64 / (1920.0 * 1080.0)).powf(0.75).max(1.0);
    ((mbps as f64 * skala).round() as u32).clamp(1, 150)
}

/// Wspólne dla wszystkich enkoderów: bitrate (VBR ze szczytem 1,5×), klatka kluczowa co 1 s, bez B-klatek.
fn argumenty_strumienia(mbps: u32, fps: u32, w: u32, h: u32) -> Vec<String> {
    let (b, g) = (bitrate_dla(mbps, w, h), fps.to_string());
    [
        "-b:v", &format!("{b}M"), "-maxrate", &format!("{}M", b * 3 / 2), "-bufsize", &format!("{b}M"),
        "-g", &g, "-bf", "0", "-force_key_frames", "expr:gte(t,n_forced)",
    ]
    .map(String::from)
    .into()
}

/// Znaczniki kolorów BT.709 (tak samo na każdej karcie i w każdym odtwarzaczu). NVENC przy wejściu RGB
/// sam przelicza kolory po swojemu i sam zapisuje znaczniki, więc go pomijamy.
fn znaczniki_koloru(enkoder: &str) -> Vec<String> {
    if enkoder.ends_with("_nvenc") {
        return Vec::new();
    }
    ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"].map(String::from).into()
}

// ---------- Uruchomienie ----------

/// Problem wykryty w trakcie nagrywania (np. zmiana rozdzielczości); strażnik w rdzeniu go odczytuje
/// i uruchamia nagrywanie od nowa.
type Problem = Arc<Mutex<Option<String>>>;

fn zglos_problem(p: &Problem, opis: String) {
    let mut g = p.zablokuj();
    if g.is_none() {
        crate::dziennik::blad(&format!("Wideo: {opis}"));
        *g = Some(opis);
    }
}

/// Uchwyt trzymający nagrywanie obrazu przy życiu; zniszczenie go zatrzymuje nagrywanie.
pub struct Wideo {
    sterowanie: Option<Sterowanie>,
    /// Wątek Desktop Duplication w Clipeonie (droga DdaRam); zatrzymuje się przy zniszczeniu
    _dda: Option<crate::dda::Przechwyt>,
    stop: Arc<AtomicBool>,
    proces: Arc<Mutex<std::process::Child>>,
    problem: Problem,
    /// Format surowego strumienia (h264 / hevc / obu) — potrzebny przy zapisie klipu
    pub format: &'static str,
    /// FPS strumienia (do zapisu klipu)
    pub fps: u32,
    /// Rozmiar zakodowanego obrazu i nazwa enkodera (film skleja tylko segmenty o tych samych)
    pub rozmiar: (u32, u32),
    pub enkoder: &'static str,
    pub droga: Droga,
    pub statystyki: Arc<Statystyki>,
    /// Enkoder nie nadąża (gra zabiera całą moc karty albo procesora)
    pub przeciazenie: Arc<AtomicBool>,
    /// Nagrywamy monitor główny zamiast odłączonego wybranego: (nazwa, stały identyfikator) wybranego
    pub zastepczy: Option<(String, String)>,
    /// Krótki opis do dziennika i diagnostyki: monitor, rozmiar, enkoder, droga
    pub opis: String,
}

impl Wideo {
    /// Problem zgłoszony przez przechwytywanie lub wątki (None = wszystko w porządku).
    pub fn problem(&self) -> Option<String> {
        self.problem.zablokuj().clone()
    }
}

impl Drop for Wideo {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(s) = self.sterowanie.take() {
            let _ = s.stop();
        }
        // Zabijamy ffmpeg od razu: zawieszony proces blokowałby wątki i restart
        let _ = self.proces.zablokuj().kill();
    }
}

/// Co trzeba wiedzieć o ekranie i enkoderze przed wyborem drogi.
struct Plan {
    monitor: Monitor,
    nazwa_monitora: String,
    zastepczy: bool,
    /// Rozmiar ekranu
    ekran: (u32, u32),
    wybor: enkodery::Wybor,
    wyjscie: Option<crate::karty::Wyjscie>,
    karta_enkodera: Option<u32>,
}

fn plan(cfg: &Config) -> Result<Plan, Blad> {
    let (nazwa, id) = cfg.aktywny_monitor();
    let (monitor, nazwa_monitora, zastepczy) = znajdz_monitor(nazwa, id)?;
    let ekran = (monitor.width()?, monitor.height()?);
    // Enkodery wymagają parzystych wymiarów; nieparzysty ekran przycinamy o piksel
    let (w, h) = (ekran.0 & !1, ekran.1 & !1);
    let wybor = enkodery::do_nagrywania(&cfg.enkoder, w, h);
    let wyjscie = crate::karty::wyjscie_monitora(&nazwa_monitora);
    let karta_enkodera = enkodery::producent(wybor.nazwa).and_then(crate::karty::indeks_karty);
    Ok(Plan { monitor, nazwa_monitora, zastepczy, ekran, wybor, wyjscie, karta_enkodera })
}

impl Plan {
    /// Ekran przycięty do parzystych wymiarów (tego wymagają enkodery).
    fn ekran_parzysty(&self) -> (u32, u32) {
        (self.ekran.0 & !1, self.ekran.1 & !1)
    }

    /// Enkoder koduje mniejszy obraz niż ekran (za duży ekran dla karty).
    fn skalowanie(&self) -> bool {
        (self.wybor.w, self.wybor.h) != self.ekran_parzysty()
    }

    fn warunki<'a>(&self, metoda: &'a str) -> Warunki<'a> {
        Warunki {
            metoda,
            enkoder_tekstury: enkodery::przyjmuje_tekstury(self.wybor.nazwa),
            ta_sama_karta: match (&self.wyjscie, self.karta_enkodera) {
                (Some(w), Some(k)) => w.karta == k,
                _ => false,
            },
            karta_enkodera: self.karta_enkodera.is_some(),
            skalowanie: self.skalowanie(),
            filtr_dda: crate::ffmpeg::ma_filtr("ddagrab"),
            filtr_gfx: crate::ffmpeg::ma_filtr("gfxcapture"),
            bez_ramki: mozliwosci_przechwytywania().bez_ramki,
            wyjscie: self.wyjscie.is_some(),
        }
    }
}

/// Drogi do wypróbowania dla bieżących ustawień, od najlepszej.
pub fn drogi(cfg: &Config) -> Vec<Droga> {
    let mut l = match plan(cfg) {
        Ok(p) => kolejnosc_drog(&p.warunki(&cfg.metoda_przechwytywania)),
        Err(_) => vec![Droga::Potok],
    };
    if cfg.tylko_gra() {
        // Obraz zatrzymujemy w wątku taktującym, więc potrzebna droga przez RAM
        l.retain(|d| d.przez_ram());
    }
    l
}

/// Startuje nagrywanie obrazu wybraną drogą. `zglos` dostaje opis błędu, gdy ffmpeg nieoczekiwanie
/// przestanie działać. `lekki` = lżejsze ustawienia enkodera (po wykryciu, że nie nadąża).
pub fn uruchom(
    cfg: &Config,
    droga: Droga,
    lekki: bool,
    bufor: impl FnOnce(&str) -> WspolnyBufor,
    zglos: impl Fn(String) + Send + 'static,
) -> Result<Wideo, Blad> {
    let p = plan(cfg)?;
    let fps = cfg.aktywne_fps();
    let enkoder = p.wybor.nazwa;
    let (w, h) = (p.wybor.w, p.wybor.h);
    let mbps = cfg.aktywny_bitrate();
    let format = enkodery::format_strumienia(enkoder);
    let opis = format!(
        "monitor {} {}x{}{}, {fps} FPS, {enkoder} {} Mb/s{}, droga {}",
        p.nazwa_monitora,
        w,
        h,
        if (w, h) != p.ekran { format!(" (ekran {}x{})", p.ekran.0, p.ekran.1) } else { String::new() },
        bitrate_dla(mbps, w, h),
        if lekki { " (lekkie ustawienia)" } else { "" },
        droga.opis()
    );
    if p.wyjscie.as_ref().is_some_and(|w| w.hdr) {
        static HDR: std::sync::Once = std::sync::Once::new();
        HDR.call_once(|| crate::dziennik::info("Monitor ma włączony HDR — nagrywam w 8 bitach (SDR)"));
    }

    let problem: Problem = Arc::new(Mutex::new(None));
    let stop = Arc::new(AtomicBool::new(false));
    let statystyki = Arc::new(Statystyki::default());
    let przeciazenie = Arc::new(AtomicBool::new(false));
    let mut sterowanie = None;
    let mut dda = None;

    let mut cmd = crate::ffmpeg::komenda_nagrywania();
    cmd.args(["-hide_banner", "-loglevel", "error"]);
    // Na macOS każda droga, która dochodzi do końca, przechodzi przez RAM (stąd ostrzeżenie o nadpisaniu)
    #[cfg_attr(not(windows), allow(unused_assignments))]
    let mut wejscie_potoku = None;
    match droga {
        #[cfg(windows)]
        Droga::Dda => {
            let wyj = p.wyjscie.clone().ok_or("nie wiadomo, do której karty podłączony jest monitor")?;
            enkodery::dziala_z_tekstura(enkoder, w, h, wyj.karta, Some(wyj.wyjscie))?;
            cmd.args(["-init_hw_device", &format!("d3d11va=gpu:{}", wyj.karta), "-filter_hw_device", "gpu"]);
            cmd.args([
                "-filter_complex",
                &format!("ddagrab=output_idx={}:framerate={fps}:draw_mouse=1:video_size={w}x{h}", wyj.wyjscie),
            ]);
        }
        #[cfg(windows)]
        Droga::Gfx => {
            let karta = p.karta_enkodera.ok_or("nie wiadomo, na której karcie koduje enkoder")?;
            // Próba na obrazie z ekranu, gdy monitor jest na karcie enkodera (klatki gfxcapture są takie same)
            let ekran = p.wyjscie.as_ref().filter(|wyj| wyj.karta == karta).map(|wyj| wyj.wyjscie);
            enkodery::dziala_z_tekstura(enkoder, w, h, karta, ekran)?;
            cmd.args(["-init_hw_device", &format!("d3d11va=gpu:{karta}"), "-filter_hw_device", "gpu"]);
            cmd.args([
                "-filter_complex",
                &format!(
                    "gfxcapture=hmonitor={}:max_framerate={fps}:capture_cursor=1:display_border=0:width={w}:height={h}:resize_mode={},fps={fps}",
                    p.monitor.as_raw_hmonitor() as usize,
                    if p.skalowanie() { "scale_aspect" } else { "crop" }
                ),
            ]);
        }
        // Na macOS ffmpeg nie ma ddagrab ani gfxcapture, więc `drogi()` ich nie proponuje
        #[cfg(not(windows))]
        Droga::Dda | Droga::Gfx => return Err("ta droga przechwytywania jest tylko na Windows".into()),
        Droga::Potok | Droga::DdaRam => {
            let (ew, eh) = p.ekran;
            let mut filtry = Vec::new();
            if p.skalowanie() {
                filtry.push(format!("scale={w}:{h}"));
            } else if (w, h) != (ew, eh) {
                filtry.push(format!("crop={w}:{h}:0:0"));
            }
            if let Some(f) = enkodery::format_wejscia(enkoder) {
                // Przeliczenie RGB -> YUV na procesorze, jawnie w BT.709 (zgodnie ze znacznikami)
                filtry.push(format!("scale=out_color_matrix=bt709:out_range=tv,format={f}"));
            }
            cmd.args(["-f", "rawvideo", "-pix_fmt", "bgra", "-s", &format!("{ew}x{eh}"), "-framerate", &fps.to_string(), "-i", "-"]);
            if !filtry.is_empty() {
                cmd.args(["-vf", &filtry.join(",")]);
            }
            if droga == Droga::DdaRam {
                let rozmiar_klatki = (ew * eh * 4) as usize;
                let wspolna = Arc::new(Mutex::new(OstatniaKlatka { piksele: vec![0; rozmiar_klatki], nowa: false }));
                let problem_dda = problem.clone();
                dda = Some(crate::dda::uruchom(&p.nazwa_monitora, p.ekran, fps, wspolna.clone(), statystyki.clone(), move |e| {
                    zglos_problem(&problem_dda, e)
                })?);
                wejscie_potoku = Some(wspolna);
            } else {
                let (s, wspolna) = uruchom_przechwyt(&p.monitor, p.ekran, fps, &problem, &statystyki)?;
                sterowanie = Some(s);
                wejscie_potoku = Some(wspolna);
            }
        }
    }
    cmd.args(enkodery::argumenty_nagrywania(enkoder, fps, lekki))
        .args(argumenty_strumienia(mbps, fps, w, h))
        .args(znaczniki_koloru(enkoder));
    if droga.w_ffmpeg() {
        cmd.args(enkodery::znaczniki_tekstur(enkoder));
    }
    cmd
        .args(["-f", format, "-"])
        .stdin(if droga.przez_ram() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut ffmpeg = match crate::ffmpeg::uruchom_nagrywanie(&mut cmd, "obraz") {
        Ok(f) => f,
        Err(e) => {
            if let Some(s) = sterowanie {
                let _ = s.stop();
            }
            return Err(crate::ffmpeg::blad_uruchomienia(&e).into());
        }
    };
    crate::dziennik::info(&format!("Wideo: {opis}"));

    // Komunikaty ffmpeg czytamy na bieżąco (pełny potok zatrzymałby enkoder); zostają ostatnie linie —
    // przy awarii ddagrab właściwa przyczyna (np. „AcquireNextFrame failed: 887a0026”) stoi linię wyżej
    // niż ogólne „Generic error in an external library”
    let ostatni_blad = Arc::new(Mutex::new(String::new()));
    {
        let ostatni = ostatni_blad.clone();
        let bledy = ffmpeg.stderr.take().unwrap();
        std::thread::spawn(move || {
            use std::io::BufRead;
            let mut linie = std::collections::VecDeque::new();
            for linia in std::io::BufReader::new(bledy).lines().map_while(Result::ok) {
                if linia.trim().is_empty() {
                    continue;
                }
                if linie.len() == 3 {
                    linie.pop_front();
                }
                linie.push_back(linia.trim().to_string());
                *ostatni.zablokuj() = linie.iter().cloned().collect::<Vec<_>>().join(" | ");
            }
        });
    }
    let wyjscie = ffmpeg.stdout.take().unwrap();
    let wejscie = ffmpeg.stdin.take();
    let proces = Arc::new(Mutex::new(ffmpeg));
    // Potok: oś czasu zaczyna się teraz (klatki nadaje nasz wątek taktujący).
    // ffmpeg: początek ustalamy przy pierwszym pakiecie (start przechwytywania trwa różnie długo).
    let t0 = droga.przez_ram().then(teraz_100ns);
    if let (Some(wspolna), Some(wejscie)) = (wejscie_potoku, wejscie) {
        let tylko_gra = cfg.tylko_gra().then(|| crate::gra::TylkoGra::nowe(&p.nazwa_monitora, cfg.wybrana_gra()));
        watek_taktujacy(
            wspolna,
            wejscie,
            fps,
            stop.clone(),
            problem.clone(),
            statystyki.clone(),
            przeciazenie.clone(),
            p.ekran,
            tylko_gra,
            p.nazwa_monitora.clone(),
        );
    }

    // Wątek czytający: dzieli strumień na klatki i wrzuca je do bufora. Bufor wybiera wołający po opisie
    // strumienia: przy takim samym obrazie (restart po chwilowej utracie ekranu) dostajemy stary bufor
    let bufor = bufor(&opis);
    let odczyt = Odczyt {
        wyjscie,
        kodek: enkodery::kodek(enkoder),
        fps,
        t0,
        droga,
        bufor,
        statystyki: statystyki.clone(),
        przeciazenie: przeciazenie.clone(),
        problem: problem.clone(),
        stop: stop.clone(),
        proces: proces.clone(),
        ostatni_blad,
        enkoder,
        zglos: Box::new(zglos),
    };
    if let Err(e) = std::thread::Builder::new().name("wideo-odczyt".into()).spawn(move || czytaj_strumien(odczyt)) {
        // Bez wątku czytającego nikt nie zatrzymałby ffmpeg ani wątku taktującego (Wideo jeszcze nie istnieje)
        stop.store(true, Ordering::SeqCst);
        let _ = proces.zablokuj().kill();
        return Err(e.into());
    }

    let (nazwa, id) = cfg.aktywny_monitor();
    let zastepczy = p.zastepczy.then(|| (nazwa.to_string(), id.to_string()));
    Ok(Wideo { sterowanie, _dda: dda, stop, proces, problem, format, fps, rozmiar: (w, h), enkoder, droga, statystyki, przeciazenie, zastepczy, opis })
}

struct Odczyt {
    wyjscie: std::process::ChildStdout,
    kodek: Kodek,
    fps: u32,
    t0: Option<i64>,
    droga: Droga,
    bufor: WspolnyBufor,
    statystyki: Arc<Statystyki>,
    przeciazenie: Arc<AtomicBool>,
    problem: Problem,
    stop: Arc<AtomicBool>,
    proces: Arc<Mutex<std::process::Child>>,
    ostatni_blad: Arc<Mutex<String>>,
    enkoder: &'static str,
    zglos: Box<dyn Fn(String) + Send>,
}

fn czytaj_strumien(mut o: Odczyt) {
    let mut parser = Dzielnik::nowy(o.kodek);
    let mut kawalek = vec![0u8; 1 << 16];
    let mut nr: i64 = 0;
    let okres_100ns = 10_000_000 / o.fps as i64;
    let mut spoznione_od: Option<Instant> = None;
    loop {
        let n = match o.wyjscie.read(&mut kawalek) {
            Ok(0) | Err(_) => {
                let _ = o.proces.zablokuj().wait();
                if !o.stop.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(100));
                    if crate::system::zamykanie_systemu() {
                        // Windows zamyka ffmpeg przy wyłączaniu komputera: enkoder jest w porządku
                        crate::dziennik::info("Wideo: Windows się zamyka");
                        return;
                    }
                    let opis = o.ostatni_blad.zablokuj().clone();
                    crate::dziennik::blad(&format!("Wideo: ffmpeg przestał działać: {opis}"));
                    // Chwilowa utrata dostępu do ekranu (UAC, blokada) to nie wina enkodera. Tak samo
                    // przechwytywanie w ffmpeg, które nie dało ani jednej klatki („received no packets”):
                    // enkoder nie dostał obrazu, więc nie ma za co go zapominać (Desktop Duplication
                    // po zmianie trybu ekranu potrafi przez chwilę nic nie dawać). I brak pamięci w komputerze:
                    // wtedy pada każdy enkoder, a sprawdzanie wszystkich po kolei tylko dokłada procesów
                    if !przejsciowy(&opis) && !bez_obrazu_z_przechwytywania(o.droga, nr, &opis) {
                        enkodery::zapomnij(o.enkoder);
                    }
                    (o.zglos)(if opis.is_empty() {
                        "enkoder wideo nieoczekiwanie się zamknął".to_string()
                    } else {
                        format!("enkoder wideo przestał działać ({opis})")
                    });
                }
                return;
            }
            Ok(n) => n,
        };
        let teraz = teraz_100ns();
        for (dane, klucz) in parser.karm(&kawalek[..n]) {
            // ffmpeg: początek osi czasu = przyjście pierwszego pakietu minus opóźnienie kodowania
            let t0 = *o.t0.get_or_insert(teraz - OPOZNIENIE_KLATEK * okres_100ns);
            let czas = t0 + nr * 10_000_000 / o.fps as i64;
            nr += 1;
            dolicz(&o.statystyki.pakiety, 1);
            dolicz(&o.statystyki.bajty, dane.len() as u64);
            // Przechwytywanie w ffmpeg: czy enkoder nadąża (pakiety nie przychodzą coraz później niż zegar).
            // Gfx pomijamy — przy nieruchomym ekranie stoi, a potem dogania powtórzonymi klatkami.
            if o.droga == Droga::Dda {
                let opoznienie = teraz - OPOZNIENIE_KLATEK * okres_100ns - czas;
                if opoznienie > 5_000_000 {
                    dolicz(&o.statystyki.spoznione, 1);
                    let od = *spoznione_od.get_or_insert_with(Instant::now);
                    if od.elapsed() > Duration::from_secs(5) {
                        o.przeciazenie.store(true, Ordering::SeqCst);
                    }
                    if opoznienie > 30_000_000 {
                        zglos_problem(&o.problem, "enkoder nie nadąża — obraz spóźnia się o ponad 3 s".into());
                    }
                } else {
                    spoznione_od = None;
                }
            }
            o.bufor.zablokuj().dodaj(Pakiet { czas, klucz, dane });
        }
    }
}

/// Czy błąd to chwilowa utrata dostępu do ekranu (okno UAC, ekran blokady, przełączenie użytkownika)
/// — wtedy wznawiamy po cichu i nie uznajemy drogi przechwytywania za zepsutą.
pub fn chwilowy(opis: &str) -> bool {
    let o = opis.to_lowercase();
    ["887a0026", "access_lost", "access lost", "80070005", "e_accessdenied", "chwilowa utrata"].iter().any(|x| o.contains(x))
        // Błąd „zewnętrznej biblioteki” w wątku filtrów (`fc#`), czyli w ddagrab / gfxcapture: Desktop
        // Duplication traci obraz, gdy gra przełącza pełny ekran albo rozdzielczość (enkoder jest w porządku)
        || (o.contains("[fc#") && (o.contains("-542398533") || o.contains("external library")))
}

/// Komputerowi skończyła się pamięć (RAM + plik stronicowania): ffmpeg nie dostaje bufora na klatkę
/// („Cannot allocate memory”), karta nie tworzy sesji enkodera („out of memory”), Windows nie uruchamia
/// nowego procesu („The paging file is too small”, os error 1455). Enkoder i droga są w porządku.
pub fn brak_pamieci(opis: &str) -> bool {
    let o = opis.to_lowercase();
    [
        "cannot allocate memory",
        "out of memory",
        "not enough memory",
        "paging file is too small",
        "plik stronicowania jest za mały",
        "za mało pamięci",
        "insufficient system resources",
        "0x8007000e",
        "os error 8)",
        "os error 14)",
        "os error 1450)",
        "os error 1455)",
    ]
    .iter()
    .any(|x| o.contains(x))
}

/// Kiedy ostatnio zabrakło pamięci (błąd z opisem jak wyżej albo prawie pełne zadeklarowanie pamięci).
static BRAK_PAMIECI: Mutex<Option<Instant>> = Mutex::new(None);

/// Tyle po braku pamięci każdy błąd nagrywania uznajemy za jego skutek. Przykład z dziennika testera
/// (RTX 3060 Ti, Krita z dużym obrazem): „Cannot allocate memory” → restart → NVENC „Invalid argument”
/// (karcie też brakowało pamięci) → Clipeon uznawał NVENC za zepsuty, sprawdzał wszystkie enkodery po kolei
/// (każdy to nowy ffmpeg, 15 s czekania) i w końcu sam padał.
const SKUTKI_BRAKU_PAMIECI: Duration = Duration::from_secs(60);

/// Czy ten błąd to (skutek) braku pamięci w komputerze. Zapamiętuje chwilę i przy pierwszym razie
/// zapisuje do dziennika stan pamięci — widać z niego, kto ją zajął.
pub fn po_braku_pamieci(opis: &str) -> bool {
    if brak_pamieci(opis) || crate::pomiar::malo_pamieci() {
        let pierwszy = BRAK_PAMIECI.zablokuj().replace(Instant::now()).is_none_or(|t| t.elapsed() > SKUTKI_BRAKU_PAMIECI);
        if pierwszy {
            crate::dziennik::info(&format!(
                "Brak pamięci w komputerze — enkodera ani drogi nie uznaję za zepsute. Pamięć: {}",
                crate::pomiar::opis_pamieci().unwrap_or_else(|| "brak danych".into())
            ));
        }
        return true;
    }
    niedawno_brak_pamieci()
}

/// Czy niedawno zabrakło pamięci (wtedy nie uruchamiamy prób enkoderów i dłużej czekamy z restartem).
pub fn niedawno_brak_pamieci() -> bool {
    BRAK_PAMIECI.zablokuj().is_some_and(|t| t.elapsed() < SKUTKI_BRAKU_PAMIECI)
}

/// Błąd, który nic nie mówi o enkoderze ani o drodze przechwytywania: chwilowa utrata obrazu z ekranu
/// albo brak pamięci w komputerze.
pub fn przejsciowy(opis: &str) -> bool {
    chwilowy(opis) || po_braku_pamieci(opis)
}

/// ffmpeg zakończył się, zanim przechwytywanie (ddagrab / gfxcapture) dało choć jedną klatkę.
fn bez_obrazu_z_przechwytywania(droga: Droga, klatki: i64, opis: &str) -> bool {
    droga.w_ffmpeg() && klatki == 0 && opis.to_lowercase().contains("received no packets")
}

// ---------- Droga „Potok”: przechwytywanie w Clipeonie ----------

/// Ostatnia klatka z ekranu, wymieniana z wątkiem taktującym.
pub(crate) struct OstatniaKlatka {
    pub(crate) piksele: Vec<u8>,
    pub(crate) nowa: bool,
}

/// Najkrótszy odstęp między klatkami przyjmowanymi z ekranu: pół okresu nagrania. Ekran nie podaje klatek
/// idealnie równo, więc próg równy całemu okresowi (tak było do 1.4.3) odrzucał klatkę, która przyszła
/// odrobinę za wcześnie po spóźnionej poprzedniej — w nagraniu w jej miejscu była powtórka (ok. 1% klatek
/// przy 60 FPS). Przy pół okresie przechodzi każda klatka ekranu 60 Hz, a przy ekranach 120 Hz i szybszych
/// kopiujemy najwyżej dwa razy więcej klatek, niż nagrywamy.
pub(crate) fn najkrotszy_odstep(fps: u32) -> Duration {
    Duration::from_secs_f64(0.5 / fps.max(1) as f64)
}

/// Gdy w chwili taktu nie ma nowej klatki, wątek taktujący czeka na nią najwyżej tę część okresu
/// (zamiast od razu powtarzać poprzednią). Zegar ekranu i nasz chodzą osobno: klatka, która przyszła
/// milisekundę po takcie, wcześniej przepadała (następna ją nadpisywała), a w nagraniu była powtórka.
const CZEKANIE_NA_KLATKE: f64 = 0.25;

/// Wątek taktujący: co 1/fps wysyła do ffmpeg najnowszą klatkę (albo powtarza poprzednią).
#[allow(clippy::too_many_arguments)]
fn watek_taktujacy(
    wspolna: Arc<Mutex<OstatniaKlatka>>,
    mut wejscie: std::process::ChildStdin,
    fps: u32,
    stop: Arc<AtomicBool>,
    problem: Problem,
    statystyki: Arc<Statystyki>,
    przeciazenie: Arc<AtomicBool>,
    rozmiar: (u32, u32),
    mut tylko_gra: Option<crate::gra::TylkoGra>,
    nazwa_monitora: String,
) {
    let okres = Duration::from_secs_f64(1.0 / fps as f64);
    let start = Instant::now();
    std::thread::Builder::new()
        .name("wideo-takt".into())
        .spawn(move || {
            let mut moja = vec![0u8; (rozmiar.0 * rozmiar.1 * 4) as usize];
            let mut miniatura = Vec::new();
            let mut n: u32 = 0;
            // Okno 1 s: ile taktów się spóźniło; 5 s z rzędu ponad 10% = enkoder nie nadąża
            let (mut spoznione_w_oknie, mut zle_sekundy) = (0u32, 0u32);
            let czekanie = okres.mul_f64(CZEKANIE_NA_KLATKE);
            let mut zatrzymany = false;
            let sprawdzaj_co = (fps / SPRAWDZENIA_OBRAZU_NA_S).max(1);
            let mut czern = Czern::default();
            while !stop.load(Ordering::SeqCst) {
                let czekaj_do = Instant::now() + czekanie;
                // „Nagrywaj tylko grę”: poza grą powtarzamy ostatnią klatkę gry (przyciemnioną)
                let gra = tylko_gra.as_mut().is_none_or(|t| t.mozna_nagrywac());
                if gra == zatrzymany {
                    zatrzymany = !gra;
                    if zatrzymany {
                        przyciemnij(&mut moja);
                        crate::dziennik::info("Na wierzchu nie ma gry — obraz stoi na ostatniej klatce gry");
                    } else {
                        crate::dziennik::info("Gra wróciła na wierzch — nagrywam obraz dalej");
                    }
                }
                if !zatrzymany {
                    loop {
                        let mut w = wspolna.zablokuj();
                        if w.nowa {
                            std::mem::swap(&mut w.piksele, &mut moja);
                            w.nowa = false;
                            break;
                        }
                        drop(w);
                        if Instant::now() >= czekaj_do || stop.load(Ordering::SeqCst) {
                            dolicz(&statystyki.powtorzone, 1);
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
                if n.is_multiple_of(sprawdzaj_co) {
                    // Stojący obraz poza grą („Nagrywaj tylko grę”) to nasza przyciemniona klatka — nie oceniamy
                    // Kursor nad czarnym obrazem to dalej czarny obraz (2026-12-23: gra dawała czerń, a ruchy
                    // myszy co chwilę zerowały licznik — strażnik ostrzegał i nigdy nie robił restartu)
                    let kursor = if zatrzymany { None } else { ekran::kursor_w_klatce(&nazwa_monitora, rozmiar) };
                    let czarna = !zatrzymany && klatka_czarna(&moja, rozmiar.0, kursor);
                    let bylo = czern.ms(Instant::now());
                    let ms = czern.ocen(czarna, zatrzymany, Instant::now());
                    if ms == 0 && bylo >= 5_000 && !zatrzymany {
                        crate::dziennik::info(&format!("Obraz: znów coś widać ({})", opis_jasnego_pola(&moja, rozmiar.0)));
                    }
                    statystyki.czarny_ms.store(ms, Ordering::Relaxed);
                    dolicz(&statystyki.sprawdzenia_obrazu, 1);
                    // Kadr do dymka: liczymy poza blokadą, pod blokadą tylko zamiana buforów
                    crate::rysunek_dymka::zmniejsz(&moja, rozmiar, crate::rysunek_dymka::MINIATURA, &mut miniatura);
                    let mut kadr = statystyki.kadr.zablokuj();
                    match kadr.as_mut() {
                        Some(k) => std::mem::swap(k, &mut miniatura),
                        None => *kadr = Some(std::mem::take(&mut miniatura)),
                    }
                }
                if wejscie.write_all(&moja).is_err() {
                    return; // ffmpeg nie żyje; wątek czytający zgłosi błąd
                }
                n += 1;
                // Czekamy do czasu następnej klatki; małe spóźnienie nadrabiamy bez spania
                let cel = start + okres * n;
                let teraz = Instant::now();
                if cel > teraz {
                    std::thread::sleep(cel - teraz);
                } else {
                    if teraz - cel > okres {
                        dolicz(&statystyki.spoznione, 1);
                        spoznione_w_oknie += 1;
                    }
                    if teraz - cel > Duration::from_secs(2) {
                        // Duża przerwa (uśpienie komputera, zawieszony enkoder): nadrabianie tysięcy klatek
                        // zalałoby enkoder, a znaczniki czasu by się rozjechały — lepiej zacząć od nowa
                        zglos_problem(&problem, "przerwa w nagrywaniu (uśpienie komputera lub zawieszony enkoder)".into());
                        return;
                    }
                }
                if n.is_multiple_of(fps) {
                    zle_sekundy = if spoznione_w_oknie * 10 > fps { zle_sekundy + 1 } else { 0 };
                    spoznione_w_oknie = 0;
                    if zle_sekundy >= 5 {
                        przeciazenie.store(true, Ordering::SeqCst);
                    }
                }
            }
        })
        .expect("wątek wideo-takt");
}

/// Ile razy na sekundę wątek taktujący sprawdza, czy obraz nie jest całkiem czarny. Pełne przejrzenie
/// klatki 1080p to ok. 1 ms (i kończy się na pierwszym jaśniejszym pikselu), więc dwa razy na sekundę
/// nic nie kosztuje.
const SPRAWDZENIA_OBRAZU_NA_S: u32 = 2;

/// Czy klatka BGRA jest całkiem czarna: każdy kanał koloru każdego piksela ≤ 3. Tak wygląda obraz,
/// gdy Windows oddaje puste klatki (2026-11-23: sesja od startu komputera nagrała 9 h czerni, a enkoder
/// pracował normalnie). Sprawdzamy każdy piksel, bo czarny ekran ładowania z małym kręciołkiem to już
/// nie awaria. Pomijamy tylko pole kursora (`kursor` = jego pozycja w klatce): sam kursor na czerni
/// to dalej czerń. Kanał alfa pomijamy (bywa 0 albo 255).
pub(crate) fn klatka_czarna(piksele: &[u8], szerokosc: u32, kursor: Option<(i32, i32)>) -> bool {
    let w = szerokosc.max(1) as usize;
    piksele.chunks_exact(4).enumerate().all(|(i, p)| {
        u32::from_le_bytes([p[0], p[1], p[2], p[3]]) & 0x00FC_FCFC == 0
            || kursor.is_some_and(|k| przy_kursorze(((i % w) as i32, (i / w) as i32), k))
    })
}

/// Pole kursora: od pozycji (punkt aktywny) `KURSOR_PRZED` w lewo/w górę i `KURSOR_ZA` w prawo/w dół —
/// mieści duże kursory (do 256 px) z punktem aktywnym w środku (celownik, I-beam).
const KURSOR_PRZED: i32 = 64;
const KURSOR_ZA: i32 = 256;

fn przy_kursorze((x, y): (i32, i32), (kx, ky): (i32, i32)) -> bool {
    x >= kx - KURSOR_PRZED && x < kx + KURSOR_ZA && y >= ky - KURSOR_PRZED && y < ky + KURSOR_ZA
}

/// Ile czasu obraz musi być widoczny bez przerwy, żeby czerń się skończyła. Pojedyncza jasna klatka
/// (powiadomienie, nakładka, mignięcie) nie zeruje licznika — inaczej strażnik nigdy nie dochodzi do restartu.
const WIDAC_PO: Duration = Duration::from_secs(2);

/// Od kiedy obraz jest czarny, z tolerancją na krótkie jasne chwile (patrz `WIDAC_PO`).
#[derive(Default)]
struct Czern {
    od: Option<Instant>,
    widac_od: Option<Instant>,
}

impl Czern {
    /// Ocena kolejnej klatki; zwraca, od ilu ms obraz jest czarny (0 = coś na nim widać).
    /// `zatrzymany` (nasza przyciemniona klatka poza grą) od razu kończy czerń.
    fn ocen(&mut self, czarna: bool, zatrzymany: bool, teraz: Instant) -> u64 {
        if zatrzymany {
            *self = Czern::default();
        } else if czarna {
            self.widac_od = None;
            self.od.get_or_insert(teraz);
        } else if self.od.is_some() && teraz.duration_since(*self.widac_od.get_or_insert(teraz)) >= WIDAC_PO {
            *self = Czern::default();
        }
        self.ms(teraz)
    }

    fn ms(&self, teraz: Instant) -> u64 {
        self.od.map_or(0, |t| (teraz.duration_since(t).as_millis() as u64).max(1))
    }
}

/// Do dziennika: gdzie na klatce są jasne piksele (żeby było widać, co przerwało czerń).
fn opis_jasnego_pola(piksele: &[u8], szerokosc: u32) -> String {
    let w = szerokosc.max(1) as usize;
    let (mut x0, mut y0, mut x1, mut y1, mut n) = (usize::MAX, usize::MAX, 0, 0, 0u64);
    for (i, p) in piksele.chunks_exact(4).enumerate() {
        if u32::from_le_bytes([p[0], p[1], p[2], p[3]]) & 0x00FC_FCFC != 0 {
            let (x, y) = (i % w, i / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            n += 1;
        }
    }
    if n == 0 {
        return "klatka czarna".into();
    }
    format!("{n} jasnych pikseli w polu {}×{} od {x0},{y0}", x1 - x0 + 1, y1 - y0 + 1)
}

/// Przyciemnia klatkę BGRA do ok. 40% jasności — znak w nagraniu, że w tym miejscu gra była schowana.
fn przyciemnij(piksele: &mut [u8]) {
    for p in piksele.chunks_exact_mut(4) {
        for k in &mut p[..3] {
            *k = (*k as u16 * 2 / 5) as u8;
        }
    }
}

// ---------- Dzielenie strumienia na klatki ----------

/// Zakodowana klatka i czy jest kluczowa. Od razu `Arc` — tak trafia do bufora, bez dodatkowej kopii.
type Klatka = (Arc<[u8]>, bool);

/// Dzieli surowy strumień enkodera na klatki i rozpoznaje klatki kluczowe:
/// H.264 / HEVC (Annex B) po znacznikach AUD, AV1 (OBU) po ogranicznikach czasowych.
struct Dzielnik {
    kodek: Kodek,
    bufor: Vec<u8>,
    skan: usize,
}

impl Dzielnik {
    fn nowy(kodek: Kodek) -> Self {
        Dzielnik { kodek, bufor: Vec::new(), skan: 0 }
    }

    fn karm(&mut self, dane: &[u8]) -> Vec<Klatka> {
        self.bufor.extend_from_slice(dane);
        match self.kodek {
            Kodek::Av1 => self.karm_av1(),
            k => self.karm_annex_b(k),
        }
    }

    fn karm_annex_b(&mut self, k: Kodek) -> Vec<Klatka> {
        // Typ jednostki NAL z pierwszego bajtu nagłówka
        let typ = |b: u8| if k == Kodek::Hevc { (b >> 1) & 0x3f } else { b & 0x1f };
        let aud = |b: u8| typ(b) == if k == Kodek::Hevc { 35 } else { 9 };
        // Klatka kluczowa: IDR (H.264: 5; HEVC: 19/20, a także CRA 21)
        let kluczowa = |b: u8| if k == Kodek::Hevc { (19..=21).contains(&typ(b)) } else { typ(b) == 5 };
        let mut klatki = Vec::new();
        // Pomijamy AUD na samym początku bufora (należy do bieżącej klatki)
        while let Some(p) = znajdz_nal(&self.bufor, self.skan.max(4), aud) {
            let klatka: Arc<[u8]> = Arc::from(&self.bufor[..p]);
            self.bufor.drain(..p);
            let klucz = znajdz_nal(&klatka, 0, kluczowa).is_some();
            klatki.push((klatka, klucz));
            self.skan = 0;
        }
        self.skan = self.bufor.len().saturating_sub(3);
        klatki
    }

    /// AV1: każda klatka (temporal unit) zaczyna się OBU typu 2; klatka kluczowa ma nagłówek sekwencji (typ 1).
    fn karm_av1(&mut self) -> Vec<Klatka> {
        let mut klatki = Vec::new();
        let mut poz = self.skan; // początek pierwszego nieprzeczytanego OBU
        let mut poczatek_klatki = 0;
        let mut klucz = false;
        while let Some((typ, dl)) = obu(&self.bufor[poz..]) {
            if typ == 2 && poz > poczatek_klatki {
                klatki.push((Arc::from(&self.bufor[poczatek_klatki..poz]), klucz));
                poczatek_klatki = poz;
                klucz = false;
            }
            klucz |= typ == 1;
            poz += dl;
        }
        // Zostawiamy niedokończoną klatkę; flaga klucza zostanie wyliczona ponownie
        self.bufor.drain(..poczatek_klatki);
        self.skan = 0;
        klatki
    }
}

/// Typ i całkowita długość pierwszego OBU (None, jeśli jeszcze niekompletne).
fn obu(d: &[u8]) -> Option<(u8, usize)> {
    let naglowek = *d.first()?;
    let typ = (naglowek >> 3) & 0x0f;
    let rozszerzenie = ((naglowek >> 2) & 1) as usize;
    // ffmpeg zapisuje OBU zawsze z polem rozmiaru (obu_has_size_field = 1)
    let mut i = 1 + rozszerzenie;
    let (mut rozmiar, mut przesuniecie) = (0usize, 0);
    loop {
        let b = *d.get(i)?;
        rozmiar |= ((b & 0x7f) as usize) << przesuniecie;
        i += 1;
        if b & 0x80 == 0 {
            break;
        }
        przesuniecie += 7;
        if przesuniecie > 56 {
            return None;
        }
    }
    let calosc = i + rozmiar;
    (d.len() >= calosc).then_some((typ, calosc))
}

/// Pozycja kodu startowego (00 00 01 lub 00 00 00 01) NAL, którego bajt nagłówka spełnia warunek.
fn znajdz_nal(dane: &[u8], od: usize, warunek: impl Fn(u8) -> bool) -> Option<usize> {
    let mut i = od;
    while i + 3 < dane.len() {
        if dane[i] == 0 && dane[i + 1] == 0 && dane[i + 2] == 1 {
            if warunek(dane[i + 3]) {
                return Some(if i > 0 && dane[i - 1] == 0 { i - 1 } else { i });
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod testy {
    use super::*;

    fn warunki() -> Warunki<'static> {
        Warunki {
            metoda: "auto",
            enkoder_tekstury: true,
            ta_sama_karta: true,
            karta_enkodera: true,
            skalowanie: false,
            filtr_dda: true,
            filtr_gfx: true,
            bez_ramki: true,
            wyjscie: true,
        }
    }

    #[test]
    fn drogi_auto() {
        assert_eq!(kolejnosc_drog(&warunki()), vec![Droga::Dda, Droga::Gfx, Droga::Potok]);
        // Monitor na innej karcie niż enkoder (laptop): Desktop Duplication odpada
        assert_eq!(kolejnosc_drog(&Warunki { ta_sama_karta: false, ..warunki() }), vec![Droga::Gfx, Droga::Potok]);
        // Zmniejszanie obrazu: ddagrab nie skaluje
        assert_eq!(kolejnosc_drog(&Warunki { skalowanie: true, ..warunki() }), vec![Droga::Gfx, Droga::Potok]);
        // Quick Sync / procesor: tylko potok
        assert_eq!(kolejnosc_drog(&Warunki { enkoder_tekstury: false, ..warunki() }), vec![Droga::Potok]);
        // Stary ffmpeg bez filtrów
        assert_eq!(kolejnosc_drog(&Warunki { filtr_dda: false, filtr_gfx: false, ..warunki() }), vec![Droga::Potok]);
    }

    #[test]
    fn drogi_na_windows_10_omijaja_zolta_ramke() {
        let win10 = Warunki { bez_ramki: false, ..warunki() };
        // DDA przez RAM przed drogami, które rysują żółtą ramkę
        assert_eq!(kolejnosc_drog(&win10), vec![Droga::Dda, Droga::DdaRam, Droga::Gfx, Droga::Potok]);
        // Także dla enkoderów bez tekstur (Quick Sync, procesor)
        assert_eq!(kolejnosc_drog(&Warunki { enkoder_tekstury: false, ..win10 }), vec![Droga::DdaRam, Droga::Potok]);
        // Nieznane wyjście karty: zostaje dawna kolejność
        assert_eq!(kolejnosc_drog(&Warunki { wyjscie: false, ..win10 }), vec![Droga::Dda, Droga::Gfx, Droga::Potok]);
        assert!(!Droga::DdaRam.w_ffmpeg());
    }

    #[test]
    fn czarna_klatka() {
        // Puste klatki z Windows: same zera, alfa bez znaczenia
        assert!(klatka_czarna(&[0u8; 16], 4, None));
        assert!(klatka_czarna(&[0, 0, 0, 255, 3, 3, 3, 0], 2, None));
        // Jeden jaśniejszy piksel (kręciołek ładowania) = obraz jest
        let mut k = vec![0u8; 1920 * 1080 * 4];
        assert!(klatka_czarna(&k, 1920, None));
        let piksel = (1000 * 1920 + 300) * 4;
        k[piksel + 2] = 4; // czerwony kanał jednego piksela (x 300, y 1000)
        assert!(!klatka_czarna(&k, 1920, None));
        // ...chyba że to kursor: jego pole się pomija
        assert!(klatka_czarna(&k, 1920, Some((290, 990))));
        assert!(klatka_czarna(&k, 1920, Some((340, 1040))));
        assert!(!klatka_czarna(&k, 1920, Some((800, 990))));
        assert!(!klatka_czarna(&k, 1920, Some((290, 400))));
        // Ciemna scena gry to nie czerń
        assert!(!klatka_czarna(&[8, 8, 8, 255], 1, None));
    }

    #[test]
    fn krotkie_jasne_chwile_nie_koncza_czerni() {
        let t0 = Instant::now();
        let ms = |s: f64| t0 + Duration::from_secs_f64(s);
        let mut c = Czern::default();
        assert_eq!(c.ocen(false, false, ms(0.0)), 0);
        assert_eq!(c.ocen(true, false, ms(0.5)), 1);
        assert_eq!(c.ocen(true, false, ms(5.5)), 5000);
        // Mignięcie (powiadomienie, nakładka): czerń trwa dalej
        assert_eq!(c.ocen(false, false, ms(6.0)), 5500);
        assert_eq!(c.ocen(false, false, ms(7.5)), 7000);
        assert_eq!(c.ocen(true, false, ms(8.0)), 7500);
        assert_eq!(c.ocen(false, false, ms(8.5)), 8000);
        assert_eq!(c.ocen(true, false, ms(20.5)), 20_000);
        // Obraz widać 2 s bez przerwy: koniec czerni
        assert_eq!(c.ocen(false, false, ms(21.0)), 20_500);
        assert_eq!(c.ocen(false, false, ms(23.0)), 0);
        assert_eq!(c.ocen(true, false, ms(23.5)), 1);
        // Stojąca klatka poza grą („Nagrywaj tylko grę”) od razu kończy czerń
        assert_eq!(c.ocen(true, true, ms(30.0)), 0);
    }

    #[test]
    fn jasne_pole_do_dziennika() {
        let mut k = vec![0u8; 8 * 4 * 4];
        assert_eq!(opis_jasnego_pola(&k, 8), "klatka czarna");
        k[(8 + 2) * 4] = 255;
        k[(2 * 8 + 4) * 4 + 1] = 255;
        assert_eq!(opis_jasnego_pola(&k, 8), "2 jasnych pikseli w polu 3×2 od 2,1");
    }

    #[test]
    fn obraz_ze_statystyk() {
        let s = Statystyki::default();
        assert_eq!(s.obraz(), Obraz::Nieznany);
        s.sprawdzenia_obrazu.store(1, Ordering::Relaxed);
        assert_eq!(s.obraz(), Obraz::Widac);
        s.czarny_ms.store(12_000, Ordering::Relaxed);
        assert_eq!(s.obraz(), Obraz::Czarny(Duration::from_secs(12)));
    }

    #[test]
    fn zapasowe_drogi() {
        assert_eq!(Droga::Potok.zapasowa(), Some(Droga::DdaRam));
        assert_eq!(Droga::DdaRam.zapasowa(), Some(Droga::Potok));
        assert_eq!(Droga::Dda.zapasowa(), None);
    }

    #[test]
    fn drogi_wymuszone() {
        assert_eq!(kolejnosc_drog(&Warunki { metoda: "potok", ..warunki() }), vec![Droga::Potok]);
        assert_eq!(kolejnosc_drog(&Warunki { metoda: "gfx", ..warunki() }), vec![Droga::Gfx, Droga::Potok]);
        assert_eq!(kolejnosc_drog(&Warunki { metoda: "dda", ..warunki() }), vec![Droga::Dda, Droga::DdaRam, Droga::Potok]);
        assert_eq!(kolejnosc_drog(&Warunki { metoda: "dda", ta_sama_karta: false, ..warunki() }), vec![Droga::DdaRam, Droga::Potok]);
        assert_eq!(kolejnosc_drog(&Warunki { metoda: "dda-ram", ..warunki() }), vec![Droga::DdaRam, Droga::Potok]);
    }

    #[test]
    fn przyciemnienie_zostawia_przezroczystosc() {
        let mut klatka = vec![255, 100, 10, 255, 0, 0, 0, 7];
        przyciemnij(&mut klatka);
        assert_eq!(klatka, vec![102, 40, 4, 255, 0, 0, 0, 7]);
    }

    #[test]
    fn nazwy_drog() {
        for d in [Droga::Dda, Droga::Gfx, Droga::DdaRam, Droga::Potok] {
            assert_eq!(Droga::z_nazwy(d.nazwa()), Some(d));
        }
        assert_eq!(Droga::z_nazwy("inna"), None);
    }

    #[test]
    fn numery_monitorow() {
        assert_eq!(numer_monitora(r"\\.\DISPLAY2"), 2);
        assert_eq!(numer_monitora(r"\\.\DISPLAY12"), 12);
        assert_eq!(numer_monitora(""), 0);
    }

    #[test]
    fn brak_obrazu_z_przechwytywania_nie_obciaza_enkodera() {
        let opis = "[out#0/h264 @ 0x1] Nothing was written into output file, because at least one of its streams received no packets.";
        assert!(bez_obrazu_z_przechwytywania(Droga::Dda, 0, opis));
        assert!(bez_obrazu_z_przechwytywania(Droga::Gfx, 0, opis));
        assert!(!bez_obrazu_z_przechwytywania(Droga::Dda, 5, opis));
        assert!(!bez_obrazu_z_przechwytywania(Droga::Potok, 0, opis));
        assert!(!bez_obrazu_z_przechwytywania(Droga::Dda, 0, "Error while opening encoder"));
        // Nieudana próba na obrazie z ekranu po wcześniejszym sukcesie: strażnik ponawia, nie odrzuca drogi
        assert!(chwilowy("chwilowa utrata obrazu z ekranu (próba h264_nvenc z karty 0 się nie udała)"));
    }

    #[test]
    fn chwilowe_bledy() {
        assert!(chwilowy("enkoder wideo przestał działać ([Parsed_ddagrab_0 @ 0x1] AcquireNextFrame failed: 887a0026)"));
        assert!(!chwilowy("enkoder wideo przestał działać (Error while opening encoder)"));
        // Fightcade przy zmianie trybu ekranu (Windows 10, NVENC, Desktop Duplication)
        assert!(chwilowy(
            "enkoder wideo przestał działać ([fc#0 @ 00000282feb192c0] Terminating thread with return code -542398533 (Generic error in an external library))"
        ));
        // Ten sam kod z enkodera (nie z filtra) to prawdziwy problem enkodera
        assert!(!chwilowy("[vost#0:0/h264_nvenc @ 0x1] Terminating thread with return code -542398533 (Generic error in an external library)"));
    }

    #[test]
    fn brak_pamieci_rozpoznany() {
        // Prawdziwe błędy z dziennika testera (RTX 3060 Ti, 2026-12-20)
        assert!(brak_pamieci("enkoder wideo przestał działać ([in#0/rawvideo @ 0000023d31eeea00] Error during demuxing: Cannot allocate memory)"));
        assert!(brak_pamieci("[h264_nvenc @ 000002a3c6ff3600] CreateBitstreamBuffer failed: out of memory (10):"));
        assert!(brak_pamieci("Nie udało się uruchomić ffmpeg: The paging file is too small for this operation to complete. (os error 1455)"));
        assert!(brak_pamieci("Nie udało się uruchomić ffmpeg: Plik stronicowania jest za mały, aby ukończyć tę operację. (os error 1455)"));
        assert!(!brak_pamieci("[vost#0:0/h264_nvenc @ 0x1] Task finished with error code: -22 (Invalid argument)"));
        assert!(!brak_pamieci("enkoder wideo przestał działać (Error while opening encoder) (os error 80)"));
        assert!(!chwilowy("Error during demuxing: Cannot allocate memory"));
    }

    /// Klatki z dzielnika jako zwykłe wektory (do porównań)
    fn wektory(k: Vec<Klatka>) -> Vec<(Vec<u8>, bool)> {
        k.into_iter().map(|(d, klucz)| (d.to_vec(), klucz)).collect()
    }

    fn nal(typ: &[u8], dane: &[u8]) -> Vec<u8> {
        let mut v = vec![0, 0, 0, 1];
        v.extend_from_slice(typ);
        v.extend_from_slice(dane);
        v
    }

    #[test]
    fn dzielnik_h264() {
        // Klatka kluczowa: AUD, SPS, PPS, IDR; potem zwykła: AUD, P
        let k1 = [nal(&[0x09], &[0xF0]), nal(&[0x67], &[1, 2, 3]), nal(&[0x68], &[4]), nal(&[0x65], &[9, 9, 9, 9])].concat();
        let k2 = [nal(&[0x09], &[0xF0]), nal(&[0x41], &[7, 7, 7])].concat();
        let k3 = nal(&[0x09], &[0xF0]);
        let strumien = [k1.clone(), k2.clone(), k3].concat();
        // Podajemy po kawałku (jak z potoku), także przecinając kody startowe
        let mut d = Dzielnik::nowy(Kodek::H264);
        let mut klatki = Vec::new();
        for kawalek in strumien.chunks(3) {
            klatki.extend(wektory(d.karm(kawalek)));
        }
        assert_eq!(klatki.len(), 2);
        assert_eq!(klatki[0], (k1, true));
        assert_eq!(klatki[1], (k2, false));
    }

    #[test]
    fn dzielnik_h264_bajt_po_bajcie_i_krotkie_kody_startowe() {
        // Kody startowe 3-bajtowe (00 00 01) też się zdarzają; klatka bez IDR nie jest kluczowa
        let krotki = |typ: u8, dane: &[u8]| [&[0u8, 0, 1, typ][..], dane].concat();
        let k1 = [krotki(0x09, &[0xF0]), krotki(0x65, &[1, 0, 2])].concat();
        let k2 = [krotki(0x09, &[0xF0]), krotki(0x41, &[3]), krotki(0x41, &[4])].concat();
        let k3 = [nal(&[0x09], &[0xF0]), nal(&[0x65], &[5])].concat();
        let strumien = [k1.clone(), k2.clone(), k3.clone(), krotki(0x09, &[0xF0])].concat();
        let mut d = Dzielnik::nowy(Kodek::H264);
        let mut klatki = Vec::new();
        for b in &strumien {
            klatki.extend(wektory(d.karm(std::slice::from_ref(b))));
        }
        assert_eq!(klatki, vec![(k1, true), (k2, false), (k3, true)]);
    }

    #[test]
    fn dzielnik_hevc() {
        // Typ NAL w HEVC: (bajt >> 1) & 0x3f; AUD = 35, IDR_W_RADL = 19, TRAIL_R = 1
        let k1 = [nal(&[35 << 1, 1], &[0x50]), nal(&[19 << 1, 1], &[5, 5, 5])].concat();
        let k2 = [nal(&[35 << 1, 1], &[0x50]), nal(&[1 << 1, 1], &[6, 6])].concat();
        let mut d = Dzielnik::nowy(Kodek::Hevc);
        let mut klatki = wektory(d.karm(&[k1.clone(), k2.clone()].concat()));
        klatki.extend(wektory(d.karm(&nal(&[35 << 1, 1], &[0x50]))));
        assert_eq!(klatki, vec![(k1, true), (k2, false)]);
    }

    #[test]
    fn dzielnik_av1() {
        // OBU: nagłówek (typ << 3 | pole rozmiaru), rozmiar (leb128), dane.
        // Ogranicznik czasowy = 2, nagłówek sekwencji = 1, klatka = 6
        let obu = |typ: u8, dane: &[u8]| [vec![(typ << 3) | 0x02, dane.len() as u8], dane.to_vec()].concat();
        let k1 = [obu(2, &[]), obu(1, &[1, 2]), obu(6, &[3, 3, 3])].concat();
        let k2 = [obu(2, &[]), obu(6, &[4, 4])].concat();
        let mut d = Dzielnik::nowy(Kodek::Av1);
        let mut klatki = Vec::new();
        for kawalek in [k1.clone(), k2.clone(), obu(2, &[])].concat().chunks(2) {
            klatki.extend(wektory(d.karm(kawalek)));
        }
        assert_eq!(klatki, vec![(k1, true), (k2, false)]);
    }

    #[test]
    fn bitrate_rosnie_z_rozdzielczoscia() {
        assert_eq!(bitrate_dla(20, 1920, 1080), 20);
        assert_eq!(bitrate_dla(20, 1280, 720), 20);
        assert!(bitrate_dla(20, 3840, 2160) > 40);
    }
}
