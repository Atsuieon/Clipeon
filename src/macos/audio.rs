// macOS: nagrywanie dźwięku. Dźwięk komputera (cały, sama gra albo wszystko poza grą) z ScreenCaptureKit,
// mikrofon przez AVFoundation w ffmpeg. Próbki idą do tego samego enkodera AAC co na Windows (ffmpeg,
// ramki ADTS do bufora), z zegarem próbek, który przerwy wypełnia ciszą — dźwięk zgadza się z obrazem.
// Typy są takie same jak w audio.rs dla Windows, żeby rdzeń był wspólny.
use crate::Zablokuj;
use crate::bufor::{Pakiet, WspolnyBufor, teraz_100ns};
use crate::sck;
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// Próbki w jednej ramce AAC.
const RAMKA_AAC: i64 = 1024;
/// Format, w jakim oddajemy próbki enkoderowi: 48 kHz, stereo, float32 z przeplotem.
const CZESTOTLIWOSC: u32 = 48_000;
const KANALY: usize = 2;
const BAJTOW_NA_PROBKE: usize = 4 * KANALY;
/// Co tyle sprawdzamy, czy nagrywanie trwa, i dopychamy ciszę, gdy nic nie przychodzi
const TAKT: Duration = Duration::from_millis(100);
/// Mikrofon, który tyle nic nie przysyła, otwieramy od nowa
const MIKROFON_ZAMARZL_PO: Duration = Duration::from_secs(3);

/// Skąd nagrywamy dźwięk.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zrodlo {
    /// Cały dźwięk komputera (poza Clipeonem)
    System,
    /// Mikrofon (wybrany w ustawieniach albo domyślny)
    Mikrofon,
    /// Sama gra; gdy gry nie widać — cały dźwięk komputera
    Gra,
    /// Wszystko poza grą (Discord, muzyka, przeglądarka); gdy gry nie widać — cisza
    Reszta,
}

impl Zrodlo {
    fn nazwa(self) -> &'static str {
        match self {
            Zrodlo::System => "dźwięk systemowy",
            Zrodlo::Mikrofon => "mikrofon",
            Zrodlo::Gra => "dźwięk gry",
            Zrodlo::Reszta => "Discord i reszta",
        }
    }
}

/// Numer procesu gry dla ścieżek „Gra” i „Discord i reszta” (0 = gry nie widać).
pub type CelDzwieku = Arc<AtomicU32>;

/// ScreenCaptureKit nagrywa dźwięk wybranych aplikacji na każdym obsługiwanym macOS (13+).
pub fn dzwiek_procesu_dostepny() -> bool {
    true
}

/// Co nagrywanie dźwięku zgłasza rdzeniowi.
#[allow(dead_code)]
pub enum Zgloszenie {
    /// Nagrywa (po starcie albo po ponownym otwarciu)
    Dziala,
    /// Urządzenie się zmieniło — otwieramy je od nowa (to nie błąd)
    Przelaczanie,
    /// Nie da się nagrywać dźwięku (opis dla użytkownika)
    Blad(String),
    /// Mikrofon nagrywa, ale chyba nie to, co trzeba
    Uwaga { opis: Option<String>, krotko: String },
}

/// Działające nagrywanie dźwięku; zniszczenie go kończy nagrywanie.
pub struct Audio {
    stop: Arc<AtomicBool>,
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// Paczka próbek z przechwytywania: czas początku (100 ns, zegar `teraz_100ns`) i próbki float32 stereo.
struct Paczka {
    czas: i64,
    probki: Vec<u8>,
}

/// Dlaczego sesja przechwytywania się skończyła bez błędu.
enum Koniec {
    /// Nagrywanie się kończy
    Stop,
    /// Zmieniła się gra: otwieramy przechwytywanie od nowa po cichu
    NowaGra,
    /// Mikrofon przestał przysyłać próbki
    Zamarzl,
}

/// Uruchamia nagrywanie dźwięku w tle. Gdy przechwytywanie się urwie, wątek otwiera je od nowa i nagrywa
/// dalej tym samym enkoderem — przerwa jest wypełniana ciszą. `wybrane` = nazwa mikrofonu (pusta =
/// domyślny), `cel` = proces gry dla źródeł `Gra` i `Reszta`.
pub fn uruchom(
    zrodlo: Zrodlo,
    wybrane: String,
    bitrate_kbps: u32,
    bufor: WspolnyBufor,
    cel: CelDzwieku,
    zglos: impl Fn(Zgloszenie) + Send + 'static,
) -> Audio {
    let stop = Arc::new(AtomicBool::new(false));
    let stop_watku = stop.clone();
    std::thread::spawn(move || {
        let mut koder: Option<Koder> = None;
        let mut blad = false;
        let mut zamarzniecia = 0u32;
        while !stop_watku.load(Ordering::SeqCst) {
            if koder.is_none() {
                match Koder::uruchom(zrodlo, bitrate_kbps, &bufor) {
                    Ok(k) => koder = Some(k),
                    Err(e) => {
                        zglos(Zgloszenie::Blad(format!("Nie można nagrywać ({}): {e}", zrodlo.nazwa())));
                        std::thread::sleep(Duration::from_secs(3));
                        continue;
                    }
                }
            }
            let k = koder.as_mut().unwrap();
            let mut ruszylo = || {
                if blad {
                    crate::dziennik::info(&format!("Dźwięk ({}): znów nagrywa", zrodlo.nazwa()));
                }
                blad = false;
                zglos(Zgloszenie::Dziala);
            };
            let wynik = sesja(zrodlo, &wybrane, &cel, &stop_watku, k, &mut ruszylo);
            let przerwa = match wynik {
                Ok(Koniec::Stop) => break,
                Ok(Koniec::NowaGra) => Duration::ZERO,
                Ok(Koniec::Zamarzl) => {
                    zamarzniecia += 1;
                    if zamarzniecia == 1 {
                        crate::dziennik::info(&format!("Dźwięk ({}): nic nie przychodzi — otwieram od nowa", zrodlo.nazwa()));
                    }
                    if zamarzniecia < 3 {
                        zglos(Zgloszenie::Przelaczanie);
                    }
                    Duration::from_millis(500)
                }
                Err(e) => {
                    blad = true;
                    zglos(Zgloszenie::Blad(format!("Nie można nagrywać ({}): {e}", zrodlo.nazwa())));
                    Duration::from_secs(2)
                }
            };
            // Oś czasu dźwięku idzie dalej (cisza), żeby po ponownym otwarciu zgadzała się z obrazem
            let koniec_przerwy = Instant::now() + przerwa;
            while Instant::now() < koniec_przerwy && !stop_watku.load(Ordering::SeqCst) {
                if koder.as_mut().is_some_and(|k| k.cisza().is_err()) {
                    koder = None;
                }
                std::thread::sleep(TAKT);
            }
            if koder.as_mut().is_some_and(|k| k.cisza().is_err()) {
                koder = None;
            }
        }
    });
    Audio { stop }
}

/// Jedna sesja przechwytywania: otwiera źródło, przekazuje próbki do enkodera, aż do końca nagrywania,
/// zmiany gry albo błędu.
fn sesja(
    zrodlo: Zrodlo,
    wybrane: &str,
    cel: &CelDzwieku,
    stop: &AtomicBool,
    koder: &mut Koder,
    ruszylo: &mut dyn FnMut(),
) -> Result<Koniec, String> {
    let (tx, rx) = mpsc::sync_channel::<Paczka>(200);
    let urwane = Arc::new(std::sync::Mutex::new(None::<String>));
    let gra = cel.load(Ordering::SeqCst);
    // Źródło żyje do końca sesji (zniszczenie zatrzymuje przechwytywanie)
    let _zrodlo: Box<dyn std::any::Any> = match zrodlo {
        Zrodlo::Mikrofon => Box::new(NagranieMikrofonu::uruchom(wybrane, tx, urwane.clone())?),
        // Gry nie widać: w „reszcie” jest cisza (cały dźwięk idzie do ścieżki „Gra”)
        Zrodlo::Reszta if gra == 0 => Box::new(()),
        _ => Box::new(dzwiek_komputera(zrodlo, gra, tx, urwane.clone())?),
    };
    ruszylo();
    let mut ostatnia = Instant::now();
    loop {
        if stop.load(Ordering::SeqCst) {
            return Ok(Koniec::Stop);
        }
        if matches!(zrodlo, Zrodlo::Gra | Zrodlo::Reszta) && cel.load(Ordering::SeqCst) != gra {
            return Ok(Koniec::NowaGra);
        }
        if let Some(opis) = urwane.zablokuj().take() {
            return Err(opis);
        }
        match rx.recv_timeout(TAKT) {
            Ok(p) => {
                ostatnia = Instant::now();
                if zrodlo == Zrodlo::Mikrofon {
                    crate::glos::probki(CZESTOTLIWOSC, KANALY as u16, 32, Some(&p.probki), (p.probki.len() / BAJTOW_NA_PROBKE) as u32);
                }
                koder.pakiet(p.czas, &p.probki).map_err(|e| format!("enkoder dźwięku przestał działać: {e}"))?;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Cisza w głośnikach: ScreenCaptureKit nic nie przysyła — dopychamy ciszę
                koder.cisza().map_err(|e| format!("enkoder dźwięku przestał działać: {e}"))?;
                if zrodlo == Zrodlo::Mikrofon && ostatnia.elapsed() > MIKROFON_ZAMARZL_PO {
                    return Ok(Koniec::Zamarzl);
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if zrodlo == Zrodlo::Reszta && gra == 0 {
                    std::thread::sleep(TAKT);
                    koder.cisza().map_err(|e| format!("enkoder dźwięku przestał działać: {e}"))?;
                    continue;
                }
                return Ok(Koniec::Zamarzl);
            }
        }
    }
}

/// Dźwięk komputera z ScreenCaptureKit: wszystko poza Clipeonem, sama gra albo wszystko poza grą.
fn dzwiek_komputera(
    zrodlo: Zrodlo,
    gra: u32,
    tx: mpsc::SyncSender<Paczka>,
    urwane: Arc<std::sync::Mutex<Option<String>>>,
) -> Result<sck::Strumien, String> {
    let zawartosc = sck::Zawartosc::pobierz()?;
    let ekran = zawartosc.ekran(objc2_core_graphics::CGMainDisplayID()).ok_or("macOS nie widzi głównego ekranu")?;
    let clipeon = std::process::id() as i32;
    let filtr = match zrodlo {
        Zrodlo::Gra if gra != 0 => {
            let aplikacje = zawartosc.aplikacje(&[gra as i32]);
            if aplikacje.is_empty() {
                // Gra bez okna na liście macOS: nagrywamy cały dźwięk (jak bez gry)
                sck::filtr_bez(&ekran, &zawartosc.aplikacje(&[clipeon]))
            } else {
                sck::filtr_tylko(&ekran, &aplikacje)
            }
        }
        Zrodlo::Reszta => sck::filtr_bez(&ekran, &zawartosc.aplikacje(&[clipeon, gra as i32])),
        _ => sck::filtr_bez(&ekran, &zawartosc.aplikacje(&[clipeon])),
    };
    // Obraz jest tu zbędny: najmniejszy, raz na sekundę
    let konfiguracja = sck::konfiguracja(2, 2, 0, false, true);
    let dzwiek: sck::Odbiorca = Box::new(move |probka| {
        if let Some(p) = paczka_z_probki(probka) {
            // Pełny kanał = wątek enkodera stoi; lepiej zgubić paczkę niż zatrzymać ScreenCaptureKit
            let _ = tx.try_send(p);
        }
    });
    sck::Strumien::uruchom("dzwiek", &filtr, &konfiguracja, None, Some(dzwiek), move |opis| {
        *urwane.zablokuj() = Some(opis);
    })
}

/// Próbki z bufora ScreenCaptureKit (float32, zwykle kanały osobno) jako float32 stereo z przeplotem.
fn paczka_z_probki(probka: &objc2_core_media::CMSampleBuffer) -> Option<Paczka> {
    let ramek = unsafe { probka.num_samples() }.max(0) as usize;
    let dane = unsafe { probka.data_buffer() }?;
    let dlugosc = unsafe { dane.data_length() };
    if ramek == 0 || dlugosc == 0 {
        return None;
    }
    let mut surowe = vec![0u8; dlugosc];
    let ok = unsafe { dane.copy_data_bytes(0, dlugosc, std::ptr::NonNull::new(surowe.as_mut_ptr().cast())?) };
    if ok != 0 {
        return None;
    }
    let (kanaly, przeplot) = match unsafe { probka.format_description() } {
        Some(opis) => {
            let asbd = unsafe { objc2_core_media::CMAudioFormatDescriptionGetStreamBasicDescription(&opis) };
            match unsafe { asbd.as_ref() } {
                // kAudioFormatFlagIsNonInterleaved = 1 << 5
                Some(a) => (a.mChannelsPerFrame.max(1) as usize, a.mFormatFlags & (1 << 5) == 0),
                None => (KANALY, false),
            }
        }
        None => (KANALY, false),
    };
    if dlugosc < ramek * 4 * kanaly {
        return None;
    }
    let probki = przeplataj(&surowe, ramek, kanaly, przeplot);
    let pts = unsafe { probka.presentation_time_stamp() };
    let teraz = teraz_100ns();
    let dlugosc_100ns = ramek as i64 * 10_000_000 / CZESTOTLIWOSC as i64;
    let mut czas = if pts.timescale > 0 { (pts.value as i128 * 10_000_000 / pts.timescale as i128) as i64 } else { 0 };
    // Znacznik z innego zegara albo bez sensu: czas przyjścia minus długość paczki
    if (czas - teraz).abs() > 20_000_000 {
        czas = teraz - dlugosc_100ns;
    }
    Some(Paczka { czas, probki })
}

/// Float32 z `kanaly` kanałami (osobno albo z przeplotem) → float32 stereo z przeplotem.
fn przeplataj(surowe: &[u8], ramek: usize, kanaly: usize, przeplot: bool) -> Vec<u8> {
    let probka = |kanal: usize, i: usize| -> [u8; 4] {
        let k = kanal.min(kanaly - 1);
        let poz = if przeplot { (i * kanaly + k) * 4 } else { (k * ramek + i) * 4 };
        surowe[poz..poz + 4].try_into().unwrap()
    };
    let mut wynik = Vec::with_capacity(ramek * BAJTOW_NA_PROBKE);
    for i in 0..ramek {
        wynik.extend_from_slice(&probka(0, i));
        wynik.extend_from_slice(&probka(1, i));
    }
    wynik
}

/// Mikrofon przez AVFoundation w ffmpeg: próbki float32 stereo 48 kHz na wyjściu, czas = chwila odczytu.
struct NagranieMikrofonu {
    ffmpeg: Child,
}

impl NagranieMikrofonu {
    fn uruchom(wybrane: &str, tx: mpsc::SyncSender<Paczka>, urwane: Arc<std::sync::Mutex<Option<String>>>) -> Result<NagranieMikrofonu, String> {
        let urzadzenie = if wybrane.is_empty() { "default".to_string() } else { wybrane.replace(':', "\\:") };
        let mut ffmpeg = crate::ffmpeg::uruchom_nagrywanie(
            crate::ffmpeg::komenda_nagrywania()
                .args(["-hide_banner", "-loglevel", "error", "-f", "avfoundation", "-i", &format!(":{urzadzenie}")])
                .args(["-f", "f32le", "-ar", &CZESTOTLIWOSC.to_string(), "-ac", &KANALY.to_string(), "-"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()),
            "mikrofon",
        )
        .map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
        let mut wyjscie = ffmpeg.stdout.take().unwrap();
        let mut bledy = ffmpeg.stderr.take().unwrap();
        std::thread::spawn(move || {
            // 20 ms na paczkę
            let mut kawalek = vec![0u8; CZESTOTLIWOSC as usize / 50 * BAJTOW_NA_PROBKE];
            loop {
                if wyjscie.read_exact(&mut kawalek).is_err() {
                    let mut tekst = String::new();
                    let _ = bledy.read_to_string(&mut tekst);
                    let tekst = tekst.trim();
                    *urwane.zablokuj() = Some(if tekst.contains("not authorized") || tekst.contains("permission") {
                        "Clipeon nie ma zgody na mikrofon. Włącz go w Ustawieniach systemowych → Prywatność i ochrona → Mikrofon.".into()
                    } else if tekst.is_empty() {
                        "mikrofon przestał działać".into()
                    } else {
                        format!("mikrofon przestał działać ({})", tekst.lines().last().unwrap_or(tekst))
                    });
                    return;
                }
                let dlugosc = (kawalek.len() / BAJTOW_NA_PROBKE) as i64 * 10_000_000 / CZESTOTLIWOSC as i64;
                if tx.send(Paczka { czas: teraz_100ns() - dlugosc, probki: kawalek.clone() }).is_err() {
                    return;
                }
            }
        });
        Ok(NagranieMikrofonu { ffmpeg })
    }
}

impl Drop for NagranieMikrofonu {
    fn drop(&mut self) {
        let _ = self.ffmpeg.kill();
        let _ = self.ffmpeg.wait();
    }
}

/// Enkoder AAC (ffmpeg) z zegarem próbek i wątkiem, który odkłada gotowe ramki do bufora.
struct Koder {
    ffmpeg: Child,
    wejscie: ChildStdin,
    czytnik: Option<std::thread::JoinHandle<()>>,
    t0: i64,
    /// Ile próbek (na kanał) już poszło do ffmpeg
    wyslane: i64,
}

impl Koder {
    fn uruchom(zrodlo: Zrodlo, bitrate_kbps: u32, bufor: &WspolnyBufor) -> Result<Koder, String> {
        let mut ffmpeg = crate::ffmpeg::uruchom_nagrywanie(
            crate::ffmpeg::komenda_nagrywania()
                .args(["-hide_banner", "-loglevel", "error"])
                .args(["-f", "f32le", "-ar", &CZESTOTLIWOSC.to_string(), "-ac", &KANALY.to_string(), "-i", "-"])
                .args(["-c:a", "aac", "-b:a", &format!("{bitrate_kbps}k"), "-ac", "2", "-f", "adts", "-"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null()),
            match zrodlo {
                Zrodlo::Mikrofon => "mikrofon",
                Zrodlo::Reszta => "Discord i reszta",
                _ => "dźwięk gry",
            },
        )
        .map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
        let wejscie = ffmpeg.stdin.take().unwrap();
        let mut wyjscie = ffmpeg.stdout.take().unwrap();
        let t0 = teraz_100ns();
        // Wątek czytający ramki ADTS. Ramka k zaczyna się w próbce k*1024, ale enkoder AAC dokleja na
        // początku 1024 próbki rozbiegu, więc odejmujemy jedną ramkę.
        let bufor_watku = bufor.clone();
        let czytnik = std::thread::spawn(move || {
            let mut dane = Vec::new();
            let mut kawalek = vec![0u8; 1 << 14];
            let mut k: i64 = 0;
            while let Ok(n @ 1..) = wyjscie.read(&mut kawalek) {
                dane.extend_from_slice(&kawalek[..n]);
                let mut poz = 0;
                loop {
                    while dane.len() - poz >= 2 && !(dane[poz] == 0xFF && dane[poz + 1] & 0xF0 == 0xF0) {
                        poz += 1;
                    }
                    let Some(dl) = dlugosc_adts(&dane[poz..]) else {
                        if dane.len() - poz >= 7 && adts_dlugosc_pola(&dane[poz..]) < 7 {
                            poz += 1;
                            continue;
                        }
                        break;
                    };
                    let czas = t0 + (k - 1) * RAMKA_AAC * 10_000_000 / CZESTOTLIWOSC as i64;
                    k += 1;
                    bufor_watku.zablokuj().dodaj(Pakiet { czas, klucz: true, dane: Arc::from(&dane[poz..poz + dl]) });
                    poz += dl;
                }
                dane.drain(..poz);
            }
        });
        Ok(Koder { ffmpeg, wejscie, czytnik: Some(czytnik), t0, wyslane: 0 })
    }

    fn probka_dla(&self, czas: i64) -> i64 {
        (czas - self.t0) * CZESTOTLIWOSC as i64 / 10_000_000
    }

    fn zera(&mut self, ile: i64) -> std::io::Result<()> {
        static ZERA: [u8; 16 * 1024] = [0; 16 * 1024];
        if ile > 0 {
            let mut bajty = ile as usize * BAJTOW_NA_PROBKE;
            while bajty > 0 {
                let n = bajty.min(ZERA.len());
                self.wejscie.write_all(&ZERA[..n])?;
                bajty -= n;
            }
            self.wyslane += ile;
        }
        Ok(())
    }

    /// Paczka próbek: luka przed nią → cisza, nakładka na już wysłane próbki → obcinamy początek.
    fn pakiet(&mut self, czas: i64, probki: &[u8]) -> std::io::Result<()> {
        let ramek = (probki.len() / BAJTOW_NA_PROBKE) as i64;
        let poczatek = self.probka_dla(czas);
        // Drobne drgania znaczników (< 5 ms) ignorujemy, żeby nie wstawiać trzasków
        let tolerancja = CZESTOTLIWOSC as i64 / 200;
        let mut pomin = 0;
        if poczatek > self.wyslane + tolerancja {
            self.zera(poczatek - self.wyslane)?;
        } else if poczatek + tolerancja < self.wyslane {
            pomin = (self.wyslane - poczatek).min(ramek);
        }
        self.wejscie.write_all(&probki[pomin as usize * BAJTOW_NA_PROBKE..])?;
        self.wyslane += ramek - pomin;
        Ok(())
    }

    /// Gdy nic nie przychodzi, dopycha ciszę do „teraz − 50 ms” (zapas na spóźnione paczki).
    fn cisza(&mut self) -> std::io::Result<()> {
        let ile = self.probka_dla(teraz_100ns() - 500_000) - self.wyslane;
        self.zera(ile)
    }
}

impl Drop for Koder {
    fn drop(&mut self) {
        let _ = self.ffmpeg.kill();
        let _ = self.ffmpeg.wait();
        if let Some(c) = self.czytnik.take() {
            let _ = c.join();
        }
    }
}

/// Pole długości z nagłówka ADTS (bez sprawdzania znacznika).
fn adts_dlugosc_pola(d: &[u8]) -> usize {
    ((d[3] as usize & 0x03) << 11) | ((d[4] as usize) << 3) | (d[5] as usize >> 5)
}

/// Długość pełnej ramki ADTS na początku danych (None, jeśli jeszcze niekompletna).
fn dlugosc_adts(d: &[u8]) -> Option<usize> {
    if d.len() < 7 || d[0] != 0xFF || d[1] & 0xF0 != 0xF0 {
        return None;
    }
    let dl = adts_dlugosc_pola(d);
    (dl >= 7 && d.len() >= dl).then_some(dl)
}

/// Mikrofon do pokazania w ustawieniach.
#[derive(serde::Serialize)]
pub struct Mikrofon {
    pub id: String,
    pub nazwa: String,
    pub domyslny: bool,
}

/// Mikrofony według AVFoundation (z listy urządzeń ffmpeg). Identyfikator to nazwa urządzenia.
pub fn mikrofony() -> Vec<Mikrofon> {
    let Ok(wynik) = crate::ffmpeg::komenda()
        .args(["-hide_banner", "-f", "avfoundation", "-list_devices", "true", "-i", ""])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
    else {
        return Vec::new();
    };
    nazwy_mikrofonow(&String::from_utf8_lossy(&wynik.stderr))
        .into_iter()
        .map(|n| Mikrofon { id: n.clone(), nazwa: n, domyslny: false })
        .collect()
}

/// Nazwy urządzeń dźwięku z wypisu `ffmpeg -f avfoundation -list_devices true`.
fn nazwy_mikrofonow(wypis: &str) -> Vec<String> {
    let mut dzwiek = false;
    let mut l = Vec::new();
    for linia in wypis.lines() {
        if linia.contains("AVFoundation audio devices") {
            dzwiek = true;
        } else if linia.contains("AVFoundation video devices") {
            dzwiek = false;
        } else if dzwiek
            && let Some(reszta) = linia.split("] [").nth(1)
            && let Some((_, nazwa)) = reszta.split_once("] ")
        {
            l.push(nazwa.trim().to_string());
        }
    }
    l
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn lista_mikrofonow_z_ffmpeg() {
        let wypis = "[AVFoundation indev @ 0x1] AVFoundation video devices:\n\
                     [AVFoundation indev @ 0x1] [0] FaceTime HD Camera\n\
                     [AVFoundation indev @ 0x1] [1] Capture screen 0\n\
                     [AVFoundation indev @ 0x1] AVFoundation audio devices:\n\
                     [AVFoundation indev @ 0x1] [0] MacBook Pro Microphone\n\
                     [AVFoundation indev @ 0x1] [1] AirPods [Pro]\n\
                     [in#0 @ 0x2] Error opening input: Input/output error";
        assert_eq!(nazwy_mikrofonow(wypis), vec!["MacBook Pro Microphone", "AirPods [Pro]"]);
    }

    #[test]
    fn kanaly_osobno_i_z_przeplotem() {
        let f = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        // L0 L1 R0 R1 → L0 R0 L1 R1
        assert_eq!(przeplataj(&f(&[1.0, 2.0, 3.0, 4.0]), 2, 2, false), f(&[1.0, 3.0, 2.0, 4.0]));
        assert_eq!(przeplataj(&f(&[1.0, 3.0, 2.0, 4.0]), 2, 2, true), f(&[1.0, 3.0, 2.0, 4.0]));
        // Mono → oba kanały
        assert_eq!(przeplataj(&f(&[5.0, 6.0]), 2, 1, false), f(&[5.0, 5.0, 6.0, 6.0]));
    }
}
