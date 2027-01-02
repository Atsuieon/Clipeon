// Szybki miks ścieżek dźwięku przy zapisie klipu.
//
// Klip z kilkoma ścieżkami ma na początku ścieżkę „Wszystko razem” (miks), bo zwykłe odtwarzacze
// i Discord grają tylko pierwszą. Jej kodowanie jednym ffmpeg trwało ok. 1 s na minutę klipu i było
// najwolniejszą częścią zapisu. Tu miks kodują równolegle krótkie procesy ffmpeg, każdy swój kawałek
// czasu, a Clipeon skleja ich ramki AAC w jeden strumień, który ffmpeg składający plik czyta z pliku
// tymczasowego. Do 1.6.1 strumień szedł przez lokalne gniazdo (127.0.0.1) w trakcie składania, ale
// u brosky'ego co kilka zapisów całość stawała na ok. 5 s — od 1.6.2 bez gniazda i z limitem czasu.
//
// Sklejenie jest bezszwowe: kodowanie ze stałą jakością (`-q:a`) nie ma stanu, który narasta w czasie,
// a każdy kawałek koduje też kilka ramek przed swoim początkiem i za końcem — ramki z granicy są takie
// same jak przy kodowaniu całości.
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Stdio};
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

/// Ścieżka wejściowa miksu: plik ADTS (cały, dla ffmpeg składającego plik), te same ramki w pamięci
/// i przesunięcie względem pierwszej klatki obrazu (sekundy).
#[derive(Clone)]
pub struct Wejscie {
    pub plik: PathBuf,
    pub przesuniecie: f64,
    pub dane: Vec<u8>,
}

/// Koduje miks `wejscia` (co najmniej dwie ścieżki) trwający ok. `ramek` ramek AAC: kawałki naraz,
/// potem sklejone ramki ADTS. Po `limit` przerywa wszystkie procesy i zwraca błąd (zapis klipu
/// składa wtedy miks zwykłym sposobem) — dymek nie może czekać na zawieszony proces.
pub fn zakoduj(wejscia: &[Wejscie], ramek: u64, limit: Duration) -> Result<Vec<u8>, String> {
    let koniec = Instant::now() + limit;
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
    // Czekamy na wszystkie naraz (każdy liczy się równolegle), najwyżej do `koniec`
    loop {
        let mut gotowe = true;
        for k in &mut kawalki {
            match k.proces.try_wait() {
                Ok(Some(_)) => {}
                Ok(None) => gotowe = false,
                Err(e) => {
                    kawalki.into_iter().for_each(Kawalek::przerwij);
                    return Err(format!("ffmpeg miksu: {e}"));
                }
            }
        }
        if gotowe {
            break;
        }
        if Instant::now() >= koniec {
            kawalki.into_iter().for_each(Kawalek::przerwij);
            return Err(format!("miks nie skończył się w {:.1} s", limit.as_secs_f64()));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut dane = Vec::new();
    for k in kawalki {
        dane.extend(k.ramki()?);
    }
    Ok(dane)
}

/// Ramki przed miejscem, od którego kawałek potrzebuje dźwięku: dekoder AAC składa każdą ramkę
/// z poprzednią, więc pierwsze ramki wycinka dają inny dźwięk niż w całej ścieżce.
const ZAPAS_DEKODERA: usize = 3;
/// Trzy ramki AAC przy 48 kHz to równo 64 ms — przesunięcie wycinka da się zapisać co do mikrosekundy
/// (jedna ramka to 21 333,(3) µs i zaokrąglenie przesunęłoby ścieżki względem siebie).
const MIKROSEKUND_NA_3_RAMKI: i64 = 64_000;

/// Ile ramek z przodu odciąć z każdej ścieżki przed kawałkiem zaczynającym się od próbki `start`:
/// wielokrotność trzech, z zapasem dla dekodera, dla ścieżki, która zaczyna się najpóźniej.
fn pominiete_ramki(start: u64, wejscia: &[Wejscie]) -> usize {
    let najpozniej = wejscia.iter().map(|w| (w.przesuniecie.max(0.0) * 48_000.0).ceil() as u64).max().unwrap_or(0);
    let ramek = (start.saturating_sub(najpozniej) / RAMKA) as usize;
    ramek.saturating_sub(ZAPAS_DEKODERA) / 3 * 3
}

fn mikrosekundy(sekundy: f64) -> i64 {
    (sekundy * 1e6).round() as i64
}

/// Sekundy z dokładnością do mikrosekundy dla `-itsoffset` (też ujemne).
fn tekst_sekund(us: i64) -> String {
    let znak = if us < 0 { "-" } else { "" };
    format!("{znak}{}.{:06}", us.unsigned_abs() / 1_000_000, us.unsigned_abs() % 1_000_000)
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
    /// Wycinki ścieżek tego kawałka (pliki tymczasowe, kasowane po zakończeniu procesu)
    pliki: Vec<PathBuf>,
}

impl Kawalek {
    fn uruchom(wejscia: &[Wejscie], od: u64, do_: u64, ostatni: bool) -> Result<Kawalek, String> {
        let pierwszy = od == RAMKA;
        let start = if pierwszy { od } else { od - ZAKLADKA };
        // Każdy proces dostaje tylko ramki wokół swojego kawałka (wycinek), a nie całe ścieżki od początku:
        // dekodowanie wszystkiego przed kawałkiem zajmowało ostatnim procesom większość czasu miksu.
        // Ze wszystkich ścieżek odcinamy tyle samo ramek z przodu, więc wszystko przesuwa się o ten sam czas.
        let pominiete = pominiete_ramki(start, wejscia);
        let mut pliki = Vec::new();
        let mut cmd = crate::ffmpeg::komenda_pilna();
        cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
        for (i, w) in wejscia.iter().enumerate() {
            let ramki = ramki_adts(&w.dane).ok_or("uszkodzona ścieżka dźwięku")?;
            // Za końcem kawałka też nie ma po co dekodować (ścieżki zaczynają się najwcześniej z obrazem)
            let do_ramki = if ostatni { ramki.len() } else { ((do_ + ZAKLADKA).div_ceil(RAMKA) as usize + ZAPAS_DEKODERA).min(ramki.len()) };
            let wycinek = ramki.get(pominiete.min(do_ramki)..do_ramki).unwrap_or_default().concat();
            let plik = w.plik.with_extension(format!("k{}-{i}.aac", od / RAMKA));
            if let Err(e) = std::fs::write(&plik, wycinek) {
                pliki.iter().for_each(|p| drop(std::fs::remove_file(p)));
                return Err(format!("Nie mogę zapisać pliku tymczasowego: {e}"));
            }
            pliki.push(plik.clone());
            let przesuniecie = mikrosekundy(w.przesuniecie) + (pominiete / 3) as i64 * MIKROSEKUND_NA_3_RAMKI;
            cmd.args(["-itsoffset", &tekst_sekund(przesuniecie), "-f", "aac", "-i"]).arg(&plik);
        }
        // atrim liczy próbki od początku tego, co wychodzi z amix — odcięte ramki przesuwają licznik
        // (sprawdzone: wynik bajt w bajt taki sam jak bez wycinków)
        let przesun = pominiete as u64 * RAMKA;
        let koniec = if ostatni { String::new() } else { format!(":end_sample={}", do_ + ZAKLADKA - przesun) };
        let wejscia_filtra: String = (0..wejscia.len()).map(|i| format!("[{i}:a]")).collect();
        let filtr = format!(
            "{wejscia_filtra}amix=inputs={}:duration=longest:normalize=0,atrim=start_sample={}{koniec},asetpts=N/SR/TB[m]",
            wejscia.len(),
            start - przesun
        );
        cmd.args(["-filter_complex", &filtr, "-map", "[m]", "-c:a", "aac", "-q:a", JAKOSC, "-f", "adts", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut proces = match crate::ffmpeg::uruchom_pilnie(&mut cmd) {
            Ok(p) => p,
            Err(e) => {
                pliki.iter().for_each(|p| drop(std::fs::remove_file(p)));
                return Err(crate::ffmpeg::blad_uruchomienia(&e));
            }
        };
        let mut stdout = proces.stdout.take().ok_or("brak wyjścia ffmpeg miksu")?;
        // Każdy kawałek czytamy osobno od razu — inaczej ffmpeg stanąłby na pełnym potoku i nie liczył równolegle
        let wyjscie = std::thread::spawn(move || {
            let mut b = Vec::new();
            stdout.read_to_end(&mut b).map(|_| b)
        });
        Ok(Kawalek { proces, wyjscie, start, od, do_, pliki })
    }

    /// Ramki AAC tego kawałka, które trafiają do pliku.
    fn ramki(mut self) -> Result<Vec<u8>, String> {
        let dane = self.wyjscie.join().map_err(|_| "wątek miksu przerwał się")?.map_err(|e| e.to_string());
        let status = self.proces.wait().map_err(|e| e.to_string());
        self.pliki.iter().for_each(|p| drop(std::fs::remove_file(p)));
        let (dane, status) = (dane?, status?);
        if !status.success() {
            return Err(format!("ffmpeg miksu zakończył się błędem: {status}"));
        }
        let ramki = ramki_adts(&dane).ok_or("ffmpeg miksu oddał uszkodzony strumień")?;
        Ok(wybierz(&ramki, self.start, self.od, self.do_).concat())
    }

    fn przerwij(mut self) {
        let _ = self.proces.kill();
        let _ = self.proces.wait();
        self.pliki.iter().for_each(|p| drop(std::fs::remove_file(p)));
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
    fn wycinek_kawalka_odcina_wielokrotnosc_trzech_ramek_z_zapasem() {
        let w = |s: f64| Wejscie { plik: PathBuf::new(), przesuniecie: s, dane: Vec::new() };
        // Kawałek od 10 s: 468 ramek przed nim, 3 zostają dla dekodera, w dół do wielokrotności 3
        assert_eq!(pominiete_ramki(480_000, &[w(0.0), w(0.01)]), 465);
        // Ścieżka, która zaczyna się 7 s później, ogranicza cięcie wszystkich (przesunięcie musi być wspólne)
        assert_eq!(pominiete_ramki(480_000, &[w(0.0), w(7.0)]), 135);
        // Początek klipu: nic nie odcinamy
        assert_eq!(pominiete_ramki(RAMKA, &[w(0.0)]), 0);
        assert_eq!(pominiete_ramki(480_000, &[w(30.0)]), 0);
        assert_eq!(tekst_sekund(12_345), "0.012345");
        assert_eq!(tekst_sekund(64_000 * 154 + 351_000), "10.207000");
        assert_eq!(tekst_sekund(-1_500_000), "-1.500000");
        assert_eq!(mikrosekundy(0.0123454), 12_345);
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
