// Miks ścieżek dźwięku na żywo: ścieżka „Wszystko razem” liczona w trakcie nagrywania.
//
// Do 1.6.5 miks kodowało przy każdym zapisie klipu kilka krótkich procesów ffmpeg (`miks.rs`). U brosky'ego
// co czwarty zapis stawał przez to na równe 5 s (dziennik 25.12–2.01: 15 z 57 zapisów po 6–12 s, zawsze
// w etapie miksu). Teraz każda ścieżka oddaje swoje próbki także tutaj, na wspólny „stół” (suma próbek
// po czasie QPC), a osobny enkoder AAC (audio::Miks) koduje sumę na bieżąco do własnego bufora. Zapis
// klipu tylko składa gotowe ramki — bez kodowania i bez dodatkowych procesów.
//
// Wszystkie ścieżki nagrywają w 48 kHz, stereo, 16 bit (audio::STALY_FORMAT); ścieżka w innym formacie
// (bardzo stare sterowniki) nie trafia na stół, a zapis wraca wtedy do starego miksu.
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Próbek na sekundę na stole.
pub const CZESTOTLIWOSC: i64 = 48_000;
const KANALY: usize = 2;
/// Tyle próbek (na kanał) mieści stół: 4 s.
const POJEMNOSC: i64 = 4 * CZESTOTLIWOSC;
/// Miks nie czeka na ścieżkę dłużej niż 2 s (połowa stołu) — reszta dźwięku nie może przez nią stać.
const NAJWIEKSZE_CZEKANIE: i64 = POJEMNOSC / 2;
/// Ścieżka, która tyle nic nie przysłała (enkoder padł, urządzenie się zmienia), nie wstrzymuje miksu.
/// Zwykle każda ścieżka dopycha ciszę co ok. 100 ms, nawet gdy nic nie gra.
pub const MILCZY_PO: Duration = Duration::from_secs(1);

/// Czas QPC (100 ns) → numer próbki na stole. 48 000 / 10 000 000 = 3 / 625.
pub fn probka(czas: i64) -> i64 {
    czas.div_euclid(625) * 3 + (czas.rem_euclid(625) * 3) / 625
}

/// Numer próbki na stole → czas QPC (100 ns).
pub fn czas(probka: i64) -> i64 {
    probka * 625 / 3
}

struct Sciezka {
    /// Do której próbki (bez niej) ścieżka już coś przysłała; None = jeszcze nic
    do_: Option<i64>,
    ostatnio: Instant,
}

/// Suma próbek wszystkich ścieżek po czasie.
pub struct Stol {
    sciezki: Vec<Sciezka>,
    /// POJEMNOSC × KANALY sum, pod indeksem (numer próbki mod POJEMNOSC)
    suma: Vec<i32>,
    /// Do której próbki (bez niej) miks już wyszedł; None = jeszcze nic nie przyszło
    wydane: Option<i64>,
    /// Któraś ścieżka nagrywa w innym formacie i nie trafia na stół: miks jest bez niej
    niepelny: bool,
    /// Zapis klipu czeka: najbliższe `wydaj` nie czeka na spóźnione ścieżki
    pospiech: bool,
}

impl Default for Stol {
    fn default() -> Self {
        Stol { sciezki: Vec::new(), suma: vec![0; POJEMNOSC as usize * KANALY], wydane: None, niepelny: false, pospiech: false }
    }
}

impl Stol {
    /// Czy na stole są wszystkie ścieżki (inaczej zapis klipu miksuje po staremu).
    pub fn pelny(&self) -> bool {
        !self.niepelny
    }

    pub fn nowa_sciezka(&mut self, teraz: Instant) -> usize {
        self.sciezki.push(Sciezka { do_: None, ostatnio: teraz });
        self.sciezki.len() - 1
    }

    /// `ile` próbek ścieżki `nr` od próbki `od`: `probki` = stereo 16 bit LE, None = cisza.
    /// Próbki sprzed tego, co już wyszło z miksu, przepadają (ścieżka spóźniła się o ponad 2 s).
    pub fn dodaj(&mut self, nr: usize, od: i64, ile: i64, probki: Option<&[u8]>, teraz: Instant) {
        if ile <= 0 || nr >= self.sciezki.len() {
            return;
        }
        let wydane = *self.wydane.get_or_insert(od);
        // Za daleko do przodu (stół pełny): najpierw miks musi pójść dalej — tego nie gubimy, tylko czekamy
        // na kolejne `wydaj`; próbki spoza stołu przepadają (zdarzyłoby się dopiero przy zegarze
        // ścieżki uciekającym o sekundy)
        let koniec = (od + ile).min(wydane + POJEMNOSC);
        if let Some(p) = probki {
            for s in od.max(wydane)..koniec {
                let i = ((s - od) as usize) * KANALY * 2;
                let Some(bajty) = p.get(i..i + KANALY * 2) else { break };
                let miejsce = (s.rem_euclid(POJEMNOSC) as usize) * KANALY;
                for k in 0..KANALY {
                    self.suma[miejsce + k] += i16::from_le_bytes([bajty[k * 2], bajty[k * 2 + 1]]) as i32;
                }
            }
        }
        let sc = &mut self.sciezki[nr];
        sc.do_ = Some(sc.do_.map_or(od + ile, |d| d.max(od + ile)));
        sc.ostatnio = teraz;
    }

    /// Zapis klipu: miks ma od razu dojść do najdalszej ścieżki. Spóźnione są zwykle loopbackiem
    /// w ciszy (ciszę dopycha co ok. 100 ms), więc koniec miksu nic nie traci.
    pub fn pospiesz(&mut self) {
        self.pospiech = true;
    }

    /// Do której próbki miks jest gotowy: tam, dokąd doszły wszystkie ścieżki, które ostatnio coś
    /// przysłały — ale nie więcej niż NAJWIEKSZE_CZEKANIE za najdalszą (przy pośpiechu: do najdalszej).
    fn gotowe_do(&self, teraz: Instant) -> Option<i64> {
        let zywe = self.sciezki.iter().filter(|s| teraz.duration_since(s.ostatnio) < MILCZY_PO).filter_map(|s| s.do_);
        let najdalej = self.sciezki.iter().filter_map(|s| s.do_).max()?;
        if self.pospiech {
            return Some(najdalej);
        }
        let wszystkie = zywe.min().unwrap_or(najdalej);
        Some(wszystkie.max(najdalej - NAJWIEKSZE_CZEKANIE))
    }

    /// Zmiksowane próbki, które są już gotowe: (numer pierwszej, stereo 16 bit LE). Suma jak amix
    /// z normalize=0 (bez ściszania), przycięta do zakresu 16 bit.
    pub fn wydaj(&mut self, teraz: Instant) -> Option<(i64, Vec<u8>)> {
        let od = self.wydane?;
        let do_ = self.gotowe_do(teraz)?.min(od + POJEMNOSC);
        self.pospiech = false;
        if do_ <= od {
            return None;
        }
        let mut bajty = Vec::with_capacity((do_ - od) as usize * KANALY * 2);
        for s in od..do_ {
            let miejsce = (s.rem_euclid(POJEMNOSC) as usize) * KANALY;
            for k in 0..KANALY {
                let v = std::mem::take(&mut self.suma[miejsce + k]).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                bajty.extend_from_slice(&v.to_le_bytes());
            }
        }
        self.wydane = Some(do_);
        Some((od, bajty))
    }
}

/// Wejście jednej ścieżki na stół (klon dla każdej ścieżki nagrywania).
#[derive(Clone)]
pub struct Ujscie {
    stol: Arc<Mutex<Stol>>,
    nr: usize,
}

impl Ujscie {
    pub fn nowe(stol: &Arc<Mutex<Stol>>) -> Ujscie {
        let nr = stol.lock().map(|mut s| s.nowa_sciezka(Instant::now())).unwrap_or(usize::MAX);
        Ujscie { stol: stol.clone(), nr }
    }

    /// Ścieżka nagrywa w formacie innym niż stół (jej próbki nie trafią do miksu).
    pub fn bez_tej_sciezki(&self) {
        if let Ok(mut s) = self.stol.lock() {
            s.niepelny = true;
        }
    }

    /// Próbki od czasu ścieżki: `od` = numer próbki na stole.
    pub fn dodaj(&self, od: i64, ile: i64, probki: Option<&[u8]>) {
        if let Ok(mut s) = self.stol.lock() {
            s.dodaj(self.nr, od, ile, probki, Instant::now());
        }
    }
}

#[cfg(test)]
mod testy {
    use super::*;

    fn probki(wartosci: &[i16]) -> Vec<u8> {
        wartosci.iter().flat_map(|v| [v.to_le_bytes(), v.to_le_bytes()]).flatten().collect()
    }

    fn lewy(bajty: &[u8]) -> Vec<i16> {
        bajty.chunks(4).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()
    }

    #[test]
    fn czas_i_probka_w_obie_strony() {
        assert_eq!(probka(10_000_000), 48_000);
        assert_eq!(czas(48_000), 10_000_000);
        // Czas QPC po kilku dniach pracy komputera: bez przepełnienia i co do próbki
        let t = 3_000_000_000_000_i64;
        assert_eq!(probka(t), t * 3 / 625);
        assert!((czas(probka(t)) - t).abs() < 209);
    }

    #[test]
    fn dwie_sciezki_sumuja_sie_po_czasie() {
        let t = Instant::now();
        let mut s = Stol::default();
        let (a, b) = (s.nowa_sciezka(t), s.nowa_sciezka(t));
        s.dodaj(a, 100, 4, Some(&probki(&[1, 2, 3, 4])), t);
        // Druga ścieżka zaczyna się dwie próbki później
        s.dodaj(b, 102, 4, Some(&probki(&[10, 10, 10, 10])), t);
        // Gotowe tylko do 104: tam skończyła się pierwsza ścieżka
        let (od, bajty) = s.wydaj(t).unwrap();
        assert_eq!(od, 100);
        assert_eq!(lewy(&bajty), [1, 2, 13, 14]);
        s.dodaj(a, 104, 2, None, t);
        let (od, bajty) = s.wydaj(t).unwrap();
        assert_eq!((od, lewy(&bajty)), (104, vec![10, 10]));
        assert!(s.wydaj(t).is_none());
    }

    #[test]
    fn pospiech_nie_czeka_na_spozniona_sciezke() {
        let t = Instant::now();
        let mut s = Stol::default();
        let (a, b) = (s.nowa_sciezka(t), s.nowa_sciezka(t));
        s.dodaj(a, 0, 100, None, t);
        s.dodaj(b, 0, 10, None, t);
        assert_eq!(s.wydaj(t).unwrap().1.len(), 10 * 4);
        s.pospiesz();
        assert_eq!(s.wydaj(t).unwrap(), (10, vec![0; 90 * 4]));
        // Pośpiech działa raz
        s.dodaj(a, 100, 10, None, t);
        assert!(s.wydaj(t).is_none());
    }

    #[test]
    fn glosna_suma_jest_przycieta() {
        let t = Instant::now();
        let mut s = Stol::default();
        let (a, b) = (s.nowa_sciezka(t), s.nowa_sciezka(t));
        s.dodaj(a, 0, 2, Some(&probki(&[30_000, -30_000])), t);
        s.dodaj(b, 0, 2, Some(&probki(&[30_000, -30_000])), t);
        assert_eq!(lewy(&s.wydaj(t).unwrap().1), [i16::MAX, i16::MIN]);
    }

    #[test]
    fn milczaca_sciezka_nie_wstrzymuje_miksu() {
        let t = Instant::now();
        let mut s = Stol::default();
        let (a, b) = (s.nowa_sciezka(t), s.nowa_sciezka(t));
        s.dodaj(a, 0, 10, None, t);
        s.dodaj(b, 0, 2, None, t);
        assert_eq!(s.wydaj(t).unwrap().1.len(), 2 * 4);
        // Sekundę później druga ścieżka dalej milczy: miks idzie za pierwszą
        s.dodaj(a, 10, 10, None, t + MILCZY_PO);
        assert_eq!(s.wydaj(t + MILCZY_PO).unwrap(), (2, vec![0; 18 * 4]));
    }

    #[test]
    fn spozniona_sciezka_czeka_najwyzej_dwie_sekundy() {
        let t = Instant::now();
        let mut s = Stol::default();
        let (a, b) = (s.nowa_sciezka(t), s.nowa_sciezka(t));
        s.dodaj(b, 0, 1, None, t);
        s.dodaj(a, 0, 3 * CZESTOTLIWOSC, None, t);
        let (od, bajty) = s.wydaj(t).unwrap();
        assert_eq!(od, 0);
        assert_eq!(bajty.len() as i64, CZESTOTLIWOSC * 4);
        // Spóźnione próbki sprzed tego, co już wyszło, przepadają, a reszta się dolicza
        s.dodaj(b, 1, CZESTOTLIWOSC + 1, Some(&probki(&vec![5; CZESTOTLIWOSC as usize + 1])), t);
        let (od, bajty) = s.wydaj(t).unwrap();
        assert_eq!(od, CZESTOTLIWOSC);
        assert_eq!(lewy(&bajty)[..2], [5, 5]);
    }

    #[test]
    fn sciezka_nowa_w_trakcie_dolicza_sie_od_swojego_poczatku() {
        let t = Instant::now();
        let mut s = Stol::default();
        let a = s.nowa_sciezka(t);
        s.dodaj(a, 0, 4, Some(&probki(&[1, 1, 1, 1])), t);
        assert_eq!(s.wydaj(t).unwrap().0, 0);
        let b = s.nowa_sciezka(t);
        s.dodaj(b, 4, 2, Some(&probki(&[7, 7])), t);
        s.dodaj(a, 4, 2, Some(&probki(&[1, 1])), t);
        assert_eq!(lewy(&s.wydaj(t).unwrap().1), [8, 8]);
    }
}
