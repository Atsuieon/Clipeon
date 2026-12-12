// Szybki miks ścieżek dźwięku przy zapisie klipu.
//
// Klip z kilkoma ścieżkami ma na początku ścieżkę „Wszystko razem” (miks), bo zwykłe odtwarzacze
// i Discord grają tylko pierwszą. Jej kodowanie jednym ffmpeg trwało ok. 1 s na minutę klipu i było
// najwolniejszą częścią zapisu. Tu miks kodują równolegle krótkie procesy ffmpeg, każdy swój kawałek
// czasu, a Clipeon skleja ich ramki AAC w jeden strumień i podaje go ffmpeg składającemu plik przez
// lokalne gniazdo (127.0.0.1), już w trakcie składania.
//
// Sklejenie jest bezszwowe: kodowanie ze stałą jakością (`-q:a`) nie ma stanu, który narasta w czasie,
// a każdy kawałek koduje też kilka ramek przed swoim początkiem i za końcem — ramki z granicy są takie
// same jak przy kodowaniu całości.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Próbek w ramce AAC.
const RAMKA: u64 = 1024;
/// Zakładka kawałka z każdej strony (ramki): okno ramki AAC sięga sąsiedniej ramki, więc ramki z granicy
/// muszą widzieć prawdziwy dźwięk po obu stronach.
const ZAKLADKA: u64 = 4 * RAMKA;
/// Najkrótszy kawałek — krótszy nie przyspiesza, tylko mnoży uruchamianie procesów.
const NAJKROTSZY_KAWALEK_S: u64 = 8;
/// Jakość AAC miksu (ok. 130–165 kb/s, zależnie od dźwięku).
const JAKOSC: &str = "1.3";
/// Ile czekamy, aż ffmpeg składający plik połączy się z gniazdem.
const CZEKANIE_NA_POLACZENIE: Duration = Duration::from_secs(10);

/// Ścieżka wejściowa miksu: plik ADTS i przesunięcie względem pierwszej klatki obrazu (sekundy).
pub struct Wejscie {
    pub plik: PathBuf,
    pub przesuniecie: f64,
}

/// Miks kodowany w tle. `adres` to wejście dla ffmpeg składającego plik.
pub struct Miks {
    pub adres: String,
    stop: Arc<AtomicBool>,
    watek: std::thread::JoinHandle<Result<(), String>>,
}

impl Miks {
    /// Czeka na koniec kodowania (wołać po zakończeniu ffmpeg składającego plik). Błąd = ścieżka miksu
    /// w pliku może być niepełna i plik trzeba złożyć zwykłym sposobem.
    pub fn zakoncz(self) -> Result<(), String> {
        self.stop.store(true, Ordering::SeqCst);
        self.watek.join().unwrap_or_else(|_| Err("wątek miksu przerwał się".into()))
    }
}

/// Zaczyna kodowanie miksu `wejscia` (co najmniej dwie ścieżki) trwającego ok. `ramek` ramek AAC.
pub fn uruchom(wejscia: &[Wejscie], ramek: u64) -> Result<Miks, String> {
    let gniazdo = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("gniazdo miksu: {e}"))?;
    gniazdo.set_nonblocking(true).map_err(|e| format!("gniazdo miksu: {e}"))?;
    let adres = format!("tcp://127.0.0.1:{}", gniazdo.local_addr().map_err(|e| e.to_string())?.port());
    let watki = std::thread::available_parallelism().map_or(2, |n| n.get());
    let granice = granice(ramek * RAMKA, ile_kawalkow(watki, ramek * RAMKA / 48_000));
    let mut kawalki = Vec::new();
    for okno in granice.windows(2) {
        match Kawalek::uruchom(wejscia, okno[0], okno[1], okno[1] == u64::MAX) {
            Ok(k) => kawalki.push(k),
            Err(e) => {
                kawalki.into_iter().for_each(Kawalek::przerwij);
                return Err(e);
            }
        }
    }
    let stop = Arc::new(AtomicBool::new(false));
    let stop_watku = stop.clone();
    let watek = std::thread::Builder::new()
        .name("miks".into())
        .spawn(move || podawaj(gniazdo, kawalki, &stop_watku))
        .map_err(|e| e.to_string())?;
    Ok(Miks { adres, stop, watek })
}

/// Ile procesów kodujących: połowa wątków procesora (druga zostaje grze), najwyżej 6,
/// i nie więcej niż kawałków po `NAJKROTSZY_KAWALEK_S` sekund.
fn ile_kawalkow(watki: usize, sekund: u64) -> usize {
    (watki / 2).clamp(1, 6).min((sekund / NAJKROTSZY_KAWALEK_S).max(1) as usize)
}

/// Granice kawałków w próbkach (wielokrotności ramki); ostatnia = `u64::MAX` (do końca dźwięku).
/// Pierwszy kawałek zaczyna się od drugiej ramki: pierwsza ramka zakodowanego strumienia to rozbieg
/// enkodera, który w pliku zajmuje miejsce pierwszej ramki dźwięku (miks ma te same czasy co ścieżki).
fn granice(probek: u64, kawalkow: usize) -> Vec<u64> {
    let dlugosc = probek.div_ceil(kawalkow as u64).div_ceil(RAMKA) * RAMKA;
    let mut g: Vec<u64> = (0..kawalkow as u64).map(|i| (i * dlugosc).max(RAMKA)).collect();
    g.push(u64::MAX);
    g
}

/// Jeden proces ffmpeg kodujący miks od `od` do `do_` (próbki), z zakładką po obu stronach.
struct Kawalek {
    proces: Child,
    wyjscie: std::thread::JoinHandle<std::io::Result<Vec<u8>>>,
    /// Pierwsza próbka podana enkoderowi i zakres ramek, które trafiają do pliku
    start: u64,
    od: u64,
    do_: u64,
}

impl Kawalek {
    fn uruchom(wejscia: &[Wejscie], od: u64, do_: u64, ostatni: bool) -> Result<Kawalek, String> {
        let pierwszy = od == RAMKA;
        let start = if pierwszy { od } else { od - ZAKLADKA };
        let koniec = if ostatni { String::new() } else { format!(":end_sample={}", do_ + ZAKLADKA) };
        let mut cmd = crate::ffmpeg::komenda();
        cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
        for w in wejscia {
            cmd.args(["-itsoffset", &format!("{:.6}", w.przesuniecie), "-f", "aac", "-i"]).arg(&w.plik);
        }
        let wejscia_filtra: String = (0..wejscia.len()).map(|i| format!("[{i}:a]")).collect();
        let filtr = format!(
            "{wejscia_filtra}amix=inputs={}:duration=longest:normalize=0,atrim=start_sample={start}{koniec},asetpts=N/SR/TB[m]",
            wejscia.len()
        );
        cmd.args(["-filter_complex", &filtr, "-map", "[m]", "-c:a", "aac", "-q:a", JAKOSC, "-f", "adts", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut proces = cmd.spawn().map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
        let mut stdout = proces.stdout.take().ok_or("brak wyjścia ffmpeg miksu")?;
        // Każdy kawałek czytamy osobno od razu — inaczej ffmpeg stanąłby na pełnym potoku i nie liczył równolegle
        let wyjscie = std::thread::spawn(move || {
            let mut b = Vec::new();
            stdout.read_to_end(&mut b).map(|_| b)
        });
        Ok(Kawalek { proces, wyjscie, start, od, do_ })
    }

    /// Ramki AAC tego kawałka, które trafiają do pliku.
    fn ramki(mut self) -> Result<Vec<u8>, String> {
        let dane = self.wyjscie.join().map_err(|_| "wątek miksu przerwał się")?.map_err(|e| e.to_string())?;
        let status = self.proces.wait().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("ffmpeg miksu zakończył się błędem: {status}"));
        }
        let ramki = ramki_adts(&dane).ok_or("ffmpeg miksu oddał uszkodzony strumień")?;
        Ok(wybierz(&ramki, self.start, self.od, self.do_).concat())
    }

    fn przerwij(mut self) {
        let _ = self.proces.kill();
        let _ = self.proces.wait();
    }
}

/// Ramki zakodowanego kawałka, które idą do pliku. Ramka `p` enkodera, któremu podano dźwięk od próbki
/// `start`, odtwarza próbki od `start + (p - 1) · RAMKA` (ramka 0 to rozbieg). Pierwszy kawałek
/// (`start == od`) zostawia rozbieg — to początek całego strumienia.
fn wybierz<'a>(ramki: &[&'a [u8]], start: u64, od: u64, do_: u64) -> Vec<&'a [u8]> {
    let pierwsza = if start == od { 0 } else { ((od - start) / RAMKA + 1) as usize };
    let ostatnia = if do_ == u64::MAX { ramki.len() } else { ((do_ - start) / RAMKA + 1) as usize };
    ramki.get(pierwsza..ostatnia.min(ramki.len())).unwrap_or_default().to_vec()
}

/// Dzieli strumień ADTS na ramki (None, gdy coś się nie zgadza).
pub fn ramki_adts(dane: &[u8]) -> Option<Vec<&[u8]>> {
    let mut ramki = Vec::new();
    let mut i = 0;
    while i < dane.len() {
        let n = dane.get(i..i + 7).filter(|h| h[0] == 0xFF && h[1] & 0xF0 == 0xF0 && h[1] & 0x06 == 0).map(|h| {
            ((h[3] as usize & 3) << 11) | ((h[4] as usize) << 3) | (h[5] as usize >> 5)
        })?;
        if n < 7 || i + n > dane.len() {
            return None;
        }
        ramki.push(&dane[i..i + n]);
        i += n;
    }
    Some(ramki)
}

/// Wątek miksu: czeka na połączenie ffmpeg składającego plik i wysyła mu kawałki po kolei, każdy zaraz
/// po zakodowaniu. Zamknięcie gniazda = koniec ścieżki.
fn podawaj(gniazdo: TcpListener, kawalki: Vec<Kawalek>, stop: &AtomicBool) -> Result<(), String> {
    let polaczenie = polacz(&gniazdo, stop);
    let mut polaczenie = match polaczenie {
        Ok(p) => p,
        Err(e) => {
            kawalki.into_iter().for_each(Kawalek::przerwij);
            return Err(e);
        }
    };
    let mut kawalki = kawalki.into_iter();
    while let Some(k) = kawalki.next() {
        let wynik = k.ramki().and_then(|r| polaczenie.write_all(&r).map_err(|e| format!("wysyłanie miksu: {e}")));
        if let Err(e) = wynik {
            kawalki.for_each(Kawalek::przerwij);
            return Err(e);
        }
    }
    polaczenie.flush().map_err(|e| e.to_string())
}

fn polacz(gniazdo: &TcpListener, stop: &AtomicBool) -> Result<TcpStream, String> {
    let koniec = Instant::now() + CZEKANIE_NA_POLACZENIE;
    loop {
        match gniazdo.accept() {
            Ok((p, _)) => {
                p.set_nonblocking(false).map_err(|e| e.to_string())?;
                return Ok(p);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if stop.load(Ordering::SeqCst) || Instant::now() >= koniec {
                    return Err("ffmpeg nie połączył się z gniazdem miksu".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(e) => return Err(format!("gniazdo miksu: {e}")),
        }
    }
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn granice_sa_wielokrotnoscia_ramki_i_pokrywaja_calosc() {
        let g = granice(48_000 * 60, 4);
        assert_eq!(g.len(), 5);
        assert_eq!(g[0], RAMKA);
        assert!(g[..4].iter().all(|x| x % RAMKA == 0));
        assert!(g[1..4].iter().all(|&x| x > 0 && x < 48_000 * 60));
        assert_eq!(g[4], u64::MAX);
        // Krótki klip: jeden kawałek
        assert_eq!(granice(48_000, 1), vec![RAMKA, u64::MAX]);
    }

    #[test]
    fn liczba_kawalkow_zalezy_od_procesora_i_dlugosci() {
        assert_eq!(ile_kawalkow(16, 60), 6);
        assert_eq!(ile_kawalkow(4, 60), 2);
        assert_eq!(ile_kawalkow(2, 60), 1);
        assert_eq!(ile_kawalkow(16, 20), 2);
        assert_eq!(ile_kawalkow(16, 5), 1);
    }

    #[test]
    fn wybierz_bierze_ramki_bez_zakladek() {
        let r: Vec<Vec<u8>> = (0..40u8).map(|i| vec![i]).collect();
        let r: Vec<&[u8]> = r.iter().map(|v| &v[..]).collect();
        // Pierwszy kawałek: od rozbiegu do granicy 10 240 (ramka p odtwarza od (p-1)·1024 + start)
        let a = wybierz(&r, RAMKA, RAMKA, 10 * RAMKA);
        assert_eq!(a.first().unwrap()[0], 0);
        assert_eq!(a.len(), 10);
        // Środkowy: start 4 ramki przed granicą, rozbieg i zakładka odpadają
        let b = wybierz(&r, 6 * RAMKA, 10 * RAMKA, 20 * RAMKA);
        assert_eq!(b.first().unwrap()[0], 5);
        assert_eq!(b.len(), 10);
        // Ostatni: do końca
        assert_eq!(wybierz(&r, 16 * RAMKA, 20 * RAMKA, u64::MAX).len(), 35);
    }

    #[test]
    fn ramki_adts_odrzucaja_smieci() {
        // Nagłówek ADTS z długością 9 bajtów
        let ramka = [0xFF, 0xF1, 0x50, 0x80, 0x01, 0x3F, 0xFC, 0xAA, 0xBB];
        let dwie = [ramka, ramka].concat();
        assert_eq!(ramki_adts(&dwie).unwrap().len(), 2);
        assert!(ramki_adts(&dwie[..12]).is_none());
        assert!(ramki_adts(&[0u8; 9]).is_none());
    }
}
