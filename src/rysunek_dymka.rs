// Rysunek dymka liczony piksel po pikselu: niska karta w jednym rzędzie (kadr z klipu, znak stanu,
// tytuł, kreska, opis albo przycisk), rogi lewy górny i prawy dolny bardziej zaokrąglone, a czas do
// zniknięcia to tło w kolorze stanu kurczące się w lewo. Bez Windows API, żeby dało się go sprawdzić
// testami; napisy dopisuje GDI w powiadomienie.rs.

/// Kolor karty (prawie czarny, jak w oknie Clipeona) i jej krycie: gra lekko przebija przez dymek.
const TLO: [f32; 3] = [15.0, 15.0, 17.0];
const KRYCIE: f32 = 0.94;
/// Rozmiar kadru z klipu w dymku (16:9), w pikselach przy skali 100%.
const KADR: (f32, f32) = (64.0, 36.0);
/// Promienie rogów karty: lewy górny, prawy górny, prawy dolny, lewy dolny (przy skali 100%).
const ROGI: [f32; 4] = [14.0, 7.0, 14.0, 7.0];
/// Rogi kadru: ten sam kształt co karta, tylko mniejszy.
const ROGI_KADRU: [f32; 4] = [10.0, 5.0, 10.0, 5.0];
/// Wysokość dymka przy skali 100%.
const WYSOKOSC: f32 = 46.0;
/// Zielone (czerwone, żółte) tło czasu: krycie koloru stanu przy lewej i prawej krawędzi dymka.
const TLO_CZASU: (f32, f32) = (0.10, 0.22);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prostokat {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Prostokat {
    /// Odległość punktu od krawędzi prostokąta o zaokrąglonych rogach (ujemna w środku).
    fn odleglosc(&self, px: f32, py: f32, r: f32) -> f32 {
        let qx = (px - (self.x + self.w / 2.0)).abs() - (self.w / 2.0 - r);
        let qy = (py - (self.y + self.h / 2.0)).abs() - (self.h / 2.0 - r);
        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
    }

    /// Jak `odleglosc`, ale każdy róg ma swój promień: [lewy górny, prawy górny, prawy dolny, lewy dolny].
    fn odleglosc_rogi(&self, px: f32, py: f32, rogi: [f32; 4]) -> f32 {
        let (lewo, gora) = (px < self.x + self.w / 2.0, py < self.y + self.h / 2.0);
        let r = match (lewo, gora) {
            (true, true) => rogi[0],
            (false, true) => rogi[1],
            (false, false) => rogi[2],
            (true, false) => rogi[3],
        };
        self.odleglosc(px, py, r.min(self.w / 2.0).min(self.h / 2.0))
    }
}

/// Odległość punktu od odcinka (a, b).
fn od_odcinka(px: f32, py: f32, (ax, ay): (f32, f32), (bx, by): (f32, f32)) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (px - ax - dx * t).hypot(py - ay - dy * t)
}

/// Znak stanu w kółku po lewej stronie napisu; od niego zależy też kolor tła czasu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Znak {
    /// Zielony ptaszek: zapisano, wszystko działa
    Ok,
    /// Czerwony wykrzyknik: nie zapisano, nie nagrywa
    Blad,
    /// Żółty wykrzyknik: ostrzeżenie (mikrofon, czarny obraz)
    Uwaga,
    /// Czerwona kropka: nagrywa się film
    Nagrywa,
    /// Biała strzałka w górę: nowa wersja
    Nowosc,
}

impl Znak {
    pub fn kolor(self) -> [u8; 3] {
        match self {
            Znak::Ok => crate::ikona::ZIELONY,
            Znak::Blad | Znak::Nagrywa => crate::ikona::CZERWONY,
            Znak::Uwaga => crate::ikona::ZOLTY,
            Znak::Nowosc => [242, 242, 242],
        }
    }
}

/// Kadr z zapisanego klipu: piksele 0x00RRGGBB wierszami od góry.
pub struct Kadr {
    pub piksele: Vec<u32>,
    pub szer: i32,
    pub wys: i32,
}

/// Rozmiar kadru w pikselach ekranu przy danej skali — o taki obrazek trzeba poprosić ffmpeg.
pub fn rozmiar_kadru(s: f32) -> (i32, i32) {
    ((KADR.0 * s).round() as i32, (KADR.1 * s).round() as i32)
}

/// Rozmiar kadru trzymanego w pamięci do dymka: tyle, ile dymek potrzebuje przy skali ekranu 300%.
pub const MINIATURA: (u32, u32) = (192, 108);

/// Zmniejsza obraz BGRA `(w, h)` do `(szer, wys)` i wypełnia nim cały kadr (nadmiar po bokach albo
/// u góry i dołu odpada, jak `force_original_aspect_ratio=increase` + `crop` w ffmpeg). Piksel wyniku to
/// średnia 2×2 próbek źródła: wystarczająco gładko jak na miniaturę, a koszt nie zależy od rozdzielczości.
pub fn zmniejsz(zrodlo: &[u8], (w, h): (u32, u32), (szer, wys): (u32, u32), wynik: &mut Vec<u8>) {
    wynik.clear();
    if w == 0 || h == 0 || szer == 0 || wys == 0 || zrodlo.len() < (w * h * 4) as usize {
        return;
    }
    let skala = (w as f32 / szer as f32).min(h as f32 / wys as f32);
    let (x0, y0) = ((w as f32 - szer as f32 * skala) / 2.0, (h as f32 - wys as f32 * skala) / 2.0);
    let probka = |p: u32, poczatek: f32, przesuniecie: f32, granica: u32| ((poczatek + (p as f32 + przesuniecie) * skala) as u32).min(granica - 1);
    wynik.reserve((szer * wys * 4) as usize);
    for y in 0..wys {
        let wiersze = [probka(y, y0, 0.25, h), probka(y, y0, 0.75, h)];
        for x in 0..szer {
            let kolumny = [probka(x, x0, 0.25, w), probka(x, x0, 0.75, w)];
            let mut suma = [0u32; 3];
            for sy in wiersze {
                for sx in kolumny {
                    let i = ((sy * w + sx) * 4) as usize;
                    for (s, k) in suma.iter_mut().zip(&zrodlo[i..i + 3]) {
                        *s += *k as u32;
                    }
                }
            }
            wynik.extend_from_slice(&[(suma[0] / 4) as u8, (suma[1] / 4) as u8, (suma[2] / 4) as u8, 255]);
        }
    }
}

/// Piksele BGRA jako 0x00RRGGBB (format kadru dymka).
pub fn piksele(bgra: &[u8]) -> Vec<u32> {
    bgra.as_chunks::<4>().0.iter().map(|p| u32::from_le_bytes([p[0], p[1], p[2], 0])).collect()
}

/// Długość klipu obok tytułu: „0:30”, „12:05”, „1:02:05”.
pub fn czas(sekundy: f64) -> String {
    let s = sekundy.max(0.0).round() as u64;
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        g => format!("{g}:{:02}:{:02}", s % 3600 / 60, s % 60),
    }
}

/// Szerokości napisów w pikselach ekranu (mierzy je GDI) — od nich zależy szerokość dymka.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tresc {
    pub kadr: bool,
    pub tytul: f32,
    /// 0 = bez opisu (i bez kreski przed nim)
    pub opis: f32,
    /// Szerokość napisu na przycisku (np. „Aktualizuj”); `None` = dymek bez przycisku i „×”
    pub przycisk: Option<f32>,
    /// Najszersza dopuszczalna karta: dłuższy opis (potem tytuł) skraca się wielokropkiem
    pub najszerszy: f32,
}

/// Rozmieszczenie części dymka w pikselach ekranu.
pub struct Uklad {
    pub szer: i32,
    pub wys: i32,
    pub s: f32,
    /// Środek i promień kółka ze znakiem stanu
    pub znak: (f32, f32, f32),
    pub kadr: Option<Prostokat>,
    pub tytul: Prostokat,
    /// Cienka pionowa kreska między tytułem a opisem
    pub kreska: Option<Prostokat>,
    pub opis: Option<Prostokat>,
    /// Biały przycisk z napisem (np. „Aktualizuj”) i „×” obok — tylko w dymku z przyciskiem
    pub przycisk: Option<Prostokat>,
    pub zamknij: Option<Prostokat>,
}

/// Gdzie kliknięto dymek z przyciskiem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wybor {
    Przycisk,
    Zamknij,
    Karta,
}

impl Uklad {
    /// Jeden rząd od lewej: [kadr] znak tytuł [| opis] [przycisk ×]. Szerokość = treść.
    pub fn nowy(s: f32, t: &Tresc) -> Uklad {
        let px = |v: f32| (v * s).round();
        let wys = px(WYSOKOSC);
        let odstep = px(11.0);
        let (mut tytul_w, mut opis_w) = (t.tytul.max(0.0).ceil(), t.opis.max(0.0).ceil());
        let przycisk_w = t.przycisk.map(|p| p.max(0.0).ceil() + px(24.0));

        // Szerokość wszystkiego poza tytułem i opisem
        let stale = (if t.kadr { px(5.0) + px(KADR.0) + odstep } else { px(14.0) })
            + px(16.0)
            + odstep
            + if opis_w > 0.0 { odstep + px(1.0) + odstep } else { 0.0 }
            + match przycisk_w {
                Some(w) => px(12.0) + w + px(6.0) + px(24.0) + px(8.0),
                None => px(16.0),
            };
        // Za szeroko: najpierw skraca się opis (do 48 px), potem tytuł (do 60 px)
        let mut nadmiar = stale + tytul_w + opis_w - t.najszerszy.max(px(200.0));
        if nadmiar > 0.0 && opis_w > 0.0 {
            let ile = nadmiar.min((opis_w - px(48.0)).max(0.0));
            opis_w -= ile;
            nadmiar -= ile;
        }
        if nadmiar > 0.0 {
            tytul_w -= nadmiar.min((tytul_w - px(60.0)).max(0.0));
        }

        let mut x = 0.0;
        let kadr = t.kadr.then(|| {
            let (kw, kh) = rozmiar_kadru(s);
            let k = Prostokat { x: px(5.0), y: ((wys - kh as f32) / 2.0).floor(), w: kw as f32, h: kh as f32 };
            x = k.x + k.w + odstep;
            k
        });
        if kadr.is_none() {
            x = px(14.0);
        }
        let znak = (x + 8.0 * s, wys / 2.0, 8.0 * s);
        x += px(16.0) + odstep;
        let tytul = Prostokat { x, y: 0.0, w: tytul_w, h: wys };
        x += tytul_w;
        let (mut kreska, mut opis) = (None, None);
        if opis_w > 0.0 {
            x += odstep;
            let h = px(14.0);
            kreska = Some(Prostokat { x, y: ((wys - h) / 2.0).floor(), w: px(1.0).max(1.0), h });
            x += px(1.0) + odstep;
            opis = Some(Prostokat { x, y: 0.0, w: opis_w, h: wys });
            x += opis_w;
        }
        let (mut przycisk, mut zamknij) = (None, None);
        match przycisk_w {
            Some(w) => {
                x += px(12.0);
                let h = px(28.0);
                przycisk = Some(Prostokat { x, y: ((wys - h) / 2.0).floor(), w, h });
                x += w + px(6.0);
                let z = px(24.0);
                zamknij = Some(Prostokat { x, y: ((wys - z) / 2.0).floor(), w: z, h: z });
                x += z + px(8.0);
            }
            None => x += px(16.0),
        }
        Uklad { szer: x as i32, wys: wys as i32, s, znak, kadr, tytul, kreska, opis, przycisk, zamknij }
    }

    /// Co jest pod kliknięciem (x, y w pikselach okna dymka). „×” ma trochę większe pole niż rysunek.
    pub fn trafienie(&self, x: f32, y: f32) -> Wybor {
        let s = self.s;
        if let Some(z) = self.zamknij
            && z.odleglosc(x, y, z.w / 2.0) <= 4.0 * s
        {
            return Wybor::Zamknij;
        }
        if let Some(p) = self.przycisk
            && p.odleglosc(x, y, 4.0 * s) <= 0.0
        {
            return Wybor::Przycisk;
        }
        Wybor::Karta
    }
}

/// Cienka obwódka tuż przy krawędzi kształtu (0..1); `d` = odległość od krawędzi.
fn obwodka(d: f32, s: f32) -> f32 {
    (0.5 - (d + s).abs() + 0.5 * s).clamp(0.0, 1.0)
}

fn mieszaj(a: [f32; 3], b: [f32; 3], ile: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * ile, a[1] + (b[1] - a[1]) * ile, a[2] + (b[2] - a[2]) * ile]
}

/// Pokrycie (0..1) rysunku w kółku znaku: ptaszek, wykrzyknik albo strzałka; `(dx, dy)` w pikselach
/// względem lewego górnego rogu kwadratu 16×16 (przy skali 100%).
fn znaczek(znak: Znak, dx: f32, dy: f32, s: f32) -> f32 {
    let (x, y) = (dx / s, dy / s);
    let kreska = |d: f32| ((0.95 - d) * s + 0.5).clamp(0.0, 1.0);
    match znak {
        Znak::Ok => kreska(od_odcinka(x, y, (4.6, 8.3), (6.8, 10.5)).min(od_odcinka(x, y, (6.8, 10.5), (11.4, 5.8)))),
        Znak::Blad | Znak::Uwaga => {
            let kropka = (((1.1 - (x - 8.0).hypot(y - 11.4)) * s) + 0.5).clamp(0.0, 1.0);
            kreska(od_odcinka(x, y, (8.0, 4.3), (8.0, 8.9))).max(kropka)
        }
        Znak::Nowosc => kreska(
            od_odcinka(x, y, (8.0, 11.6), (8.0, 4.8))
                .min(od_odcinka(x, y, (5.2, 7.4), (8.0, 4.6)))
                .min(od_odcinka(x, y, (8.0, 4.6), (10.8, 7.4))),
        ),
        Znak::Nagrywa => (((3.2 - (x - 8.0).hypot(y - 8.0)) * s) + 0.5).clamp(0.0, 1.0),
    }
}

/// Rysuje dymek bez napisów do `piksele` (0x00RRGGBB) i zwraca krycie każdego piksela (0..1): zero
/// poza kartą, pełne na kadrze i przycisku, a na reszcie karty lekko przepuszcza grę. `tlo_czasu`
/// = karta zabarwiona kolorem stanu (rysuje się ją raz z, raz bez tła i skleja w `sklej`).
pub fn rysuj(piksele: &mut [u32], u: &Uklad, znak: Znak, kadr: Option<&Kadr>, tlo_czasu: bool) -> Vec<f32> {
    let s = u.s;
    let karta = Prostokat { x: 0.0, y: 0.0, w: u.szer as f32, h: u.wys as f32 };
    let rogi = ROGI.map(|r| r * s);
    let rogi_kadru = ROGI_KADRU.map(|r| r * s);
    let akcent = znak.kolor().map(f32::from);
    let (zx, zy, zr) = u.znak;
    // Ciemny kolor rysunku w kółku: kolor stanu prawie w czerni (na białej strzałce — czarny)
    let ciemny = if znak == Znak::Nowosc { [17.0; 3] } else { akcent.map(|v| v * 0.14) };
    // Kadr w złym rozmiarze pomijamy, zamiast czytać poza obrazkiem
    let kadr = u.kadr.zip(kadr.filter(|k| k.szer > 0 && k.wys > 0 && k.piksele.len() == (k.szer * k.wys) as usize));
    let mut krycie = vec![0.0f32; piksele.len()];
    for y in 0..u.wys {
        for x in 0..u.szer {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = karta.odleglosc_rogi(px, py, rogi);
            let mut kol = TLO;
            if tlo_czasu {
                let ile = TLO_CZASU.0 + (TLO_CZASU.1 - TLO_CZASU.0) * px / karta.w;
                kol = mieszaj(kol, akcent, ile);
            }
            kol = mieszaj(kol, [255.0; 3], obwodka(d, s) * 0.09);
            let mut pelne = 0.0;

            if let Some((p, k)) = kadr {
                let dk = p.odleglosc_rogi(px, py, rogi_kadru);
                pelne = (0.5 - dk).clamp(0.0, 1.0);
                if pelne > 0.0 {
                    let ix = (x - p.x as i32).clamp(0, k.szer - 1);
                    let iy = (y - p.y as i32).clamp(0, k.wys - 1);
                    let v = k.piksele[(iy * k.szer + ix) as usize];
                    let mut obraz = [((v >> 16) & 0xff) as f32, ((v >> 8) & 0xff) as f32, (v & 0xff) as f32];
                    // Jasna kreska na brzegu kadru odcina ciemne kadry od karty
                    obraz = mieszaj(obraz, [255.0; 3], obwodka(dk, s) * 0.12);
                    kol = mieszaj(kol, obraz, pelne);
                }
            }

            if let Some(k) = u.kreska {
                let w = (0.5 - k.odleglosc(px, py, 0.0)).clamp(0.0, 1.0);
                kol = mieszaj(kol, [255.0; 3], w * 0.14);
            }

            // Biały przycisk (pełne krycie) i szary „×” bez tła
            if let Some(p) = u.przycisk {
                let w = (0.5 - p.odleglosc(px, py, 4.0 * s)).clamp(0.0, 1.0);
                kol = mieszaj(kol, [242.0; 3], w);
                pelne = pelne.max(w);
            }
            if let Some(z) = u.zamknij {
                let (sx, sy) = (z.x + z.w / 2.0, z.y + z.h / 2.0);
                // Dwie kreski „×”: odległość od przekątnych kwadratu o boku 9 px
                let ramie = 4.5 * s;
                let (qx, qy) = ((px - sx).abs(), (py - sy).abs());
                let na_przekatnej = (qx - qy).abs() / std::f32::consts::SQRT_2;
                let poza = (qx.max(qy) - ramie).max(0.0);
                let kreska = (0.75 * s + 0.5 - na_przekatnej.hypot(poza)).clamp(0.0, 1.0);
                kol = mieszaj(kol, [142.0, 142.0, 147.0], kreska);
            }

            // Kółko ze znakiem stanu (pełne krycie, żeby nie przebijała przez nie gra)
            let dz = (px - zx).hypot(py - zy) - zr;
            let w = (0.5 - dz).clamp(0.0, 1.0);
            if w > 0.0 {
                let (lx, ly) = (px - (zx - zr), py - (zy - zr));
                let rysunek = mieszaj(akcent, ciemny, znaczek(znak, lx, ly, s));
                kol = mieszaj(kol, rysunek, w);
                pelne = pelne.max(w);
            }

            let i = (y * u.szer + x) as usize;
            piksele[i] = ((kol[0] as u32) << 16) | ((kol[1] as u32) << 8) | kol[2] as u32;
            krycie[i] = (0.5 - d).clamp(0.0, 1.0) * (KRYCIE + (1.0 - KRYCIE) * pelne);
        }
    }
    krycie
}

/// Skleja klatkę dymka: na lewo od `ile` × szerokość karta z tłem czasu (`z_tlem`), na prawo bez
/// (`bez_tla`), a na granicy cienka linia w kolorze stanu. Linia chowa się pod napisami, kadrem i
/// przyciskiem, bo rysuje się tylko tam, gdzie tło czasu w ogóle widać. Obie klatki i wynik są już
/// pomnożone przez alfę (premultiplied), `ile` (1 → 0) to część czasu, jaka została do zniknięcia.
pub fn sklej(wynik: &mut [u32], bez_tla: &[u32], z_tlem: &[u32], u: &Uklad, znak: Znak, ile: f32) {
    let koniec = u.szer as f32 * ile.clamp(0.0, 1.0);
    let akcent = znak.kolor();
    let linia_widac = ile > 0.0 && ile < 1.0;
    for y in 0..u.wys {
        for x in 0..u.szer {
            let i = (y * u.szer + x) as usize;
            let (a, b) = (bez_tla[i], z_tlem[i]);
            if a == b {
                wynik[i] = a;
                continue;
            }
            let k = (koniec - x as f32).clamp(0.0, 1.0);
            let linia = if linia_widac { (1.0 - (x as f32 + 0.5 - (koniec - 0.5)).abs()).clamp(0.0, 1.0) * 0.55 } else { 0.0 };
            let alfa = (b >> 24) as f32;
            let kanal = |przesuniecie: u32, barwa: u8| {
                let (ka, kb) = (((a >> przesuniecie) & 0xff) as f32, ((b >> przesuniecie) & 0xff) as f32);
                let v = ka + (kb - ka) * k;
                let cel = f32::from(barwa) * alfa / 255.0;
                ((v + (cel - v) * linia).round() as u32).min(255) << przesuniecie
            };
            wynik[i] = kanal(24, 255) | kanal(16, akcent[0]) | kanal(8, akcent[1]) | kanal(0, akcent[2]);
        }
    }
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn zmniejsz_wypelnia_kadr_i_odcina_boki() {
        // Obraz 32×9: lewa i prawa ćwiartka czerwona, środek niebieski. Kadr 16:9 bierze tylko środek.
        let (w, h) = (32u32, 9u32);
        let mut obraz = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                obraz.extend_from_slice(if (8..24).contains(&x) { &[255, 0, 0, 255] } else { &[0, 0, 255, 255] });
            }
        }
        let mut wynik = Vec::new();
        zmniejsz(&obraz, (w, h), (16, 9), &mut wynik);
        assert_eq!(wynik.len(), 16 * 9 * 4);
        assert!(piksele(&wynik).iter().all(|&p| p == 0x0000_00FF), "do kadru weszły odcięte boki");
        // Złe dane wejściowe: pusty wynik zamiast paniki
        zmniejsz(&obraz[..10], (w, h), (16, 9), &mut wynik);
        assert!(wynik.is_empty());
    }

    fn kadr(s: f32, kolor: u32) -> Kadr {
        let (szer, wys) = rozmiar_kadru(s);
        Kadr { piksele: vec![kolor; (szer * wys) as usize], szer, wys }
    }

    fn tresc(kadr: bool, opis: f32) -> Tresc {
        Tresc { kadr, tytul: 92.0, opis, przycisk: None, najszerszy: 2000.0 }
    }

    #[test]
    fn czas_obok_tytulu() {
        assert_eq!(czas(30.2), "0:30");
        assert_eq!(czas(725.0), "12:05");
        assert_eq!(czas(3725.0), "1:02:05");
        assert_eq!(czas(-1.0), "0:00");
    }

    #[test]
    fn wszystko_w_jednym_rzedzie_przy_kazdej_skali() {
        for s in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5] {
            let u = Uklad::nowy(s, &tresc(true, 26.0 * s));
            let (k, t, kr, o) = (u.kadr.unwrap(), u.tytul, u.kreska.unwrap(), u.opis.unwrap());
            assert_eq!((k.w as i32, k.h as i32), rozmiar_kadru(s));
            assert_eq!(u.wys, (WYSOKOSC * s).round() as i32);
            assert!(k.x > 0.0 && k.y > 0.0 && k.y + k.h < u.wys as f32, "skala {s}");
            let (zx, _, zr) = u.znak;
            assert!(k.x + k.w < zx - zr && zx + zr < t.x, "skala {s}");
            assert!(t.x + t.w < kr.x && kr.x + kr.w < o.x && o.x + o.w < u.szer as f32, "skala {s}");
        }
    }

    #[test]
    fn szerokosc_zalezy_od_tresci() {
        let krotki = Uklad::nowy(1.0, &tresc(false, 0.0));
        let z_opisem = Uklad::nowy(1.0, &tresc(false, 100.0));
        assert!(krotki.kreska.is_none() && krotki.opis.is_none());
        assert_eq!(z_opisem.szer - krotki.szer, 100 + 11 + 1 + 11);
        // Bez kadru znak stoi bliżej lewej krawędzi
        assert!(krotki.znak.0 < Uklad::nowy(1.0, &tresc(true, 0.0)).znak.0);
    }

    #[test]
    fn za_dlugi_opis_skraca_sie_do_najszerszego() {
        let t = Tresc { najszerszy: 400.0, ..tresc(true, 900.0) };
        let u = Uklad::nowy(1.0, &t);
        assert!(u.szer <= 400, "{}", u.szer);
        assert_eq!(u.tytul.w, 92.0, "tytuł skraca się dopiero po opisie");
        assert!(u.opis.unwrap().w >= 48.0);
    }

    #[test]
    fn rogi_lewy_gorny_i_prawy_dolny_bardziej_zaokraglone() {
        let u = Uklad::nowy(1.0, &tresc(true, 26.0));
        let mut piksele = vec![0u32; (u.szer * u.wys) as usize];
        let krycie = rysuj(&mut piksele, &u, Znak::Ok, Some(&kadr(1.0, 0x0010_80F0)), false);
        let k = |x: i32, y: i32| krycie[(y * u.szer + x) as usize];
        // Piksel (3, 3) od rogu: poza kartą przy promieniu 14 px, na karcie przy 7 px
        assert_eq!(k(3, 3), 0.0);
        assert_eq!(k(u.szer - 4, u.wys - 4), 0.0);
        assert!(k(u.szer - 4, 3) > 0.9);
        assert!(k(3, u.wys - 4) > 0.9);
    }

    #[test]
    fn kadr_i_znak_sa_pelne_a_karta_przepuszcza_gre() {
        let u = Uklad::nowy(1.0, &tresc(true, 26.0));
        let mut piksele = vec![0u32; (u.szer * u.wys) as usize];
        let krycie = rysuj(&mut piksele, &u, Znak::Ok, Some(&kadr(1.0, 0x0010_80F0)), false);
        let i = |x: f32, y: f32| (y as i32 * u.szer + x as i32) as usize;
        let k = u.kadr.unwrap();
        // Środek kadru: kolor z klipu, pełne krycie
        assert_eq!(piksele[i(k.x + k.w / 2.0, k.y + k.h / 2.0)], 0x0010_80F0);
        assert_eq!(krycie[i(k.x + k.w / 2.0, k.y + k.h / 2.0)], 1.0);
        // Karta za tytułem: ciemna i lekko przezroczysta
        let t = u.tytul;
        assert_eq!(piksele[i(t.x + 3.0, 5.0)], 0x000F_0F11);
        assert!((krycie[i(t.x + 3.0, 5.0)] - KRYCIE).abs() < 1e-6);
        // Kółko znaku: kolor stanu przy brzegu, ciemny ptaszek w środku kreski
        let (zx, zy, zr) = u.znak;
        let [r, g, b] = Znak::Ok.kolor();
        assert_eq!(piksele[i(zx - zr + 2.0, zy)], u32::from_be_bytes([0, r, g, b]));
        assert!(piksele[i(zx - zr + 6.8, zy - zr + 10.5)] >> 8 & 0xff < 60, "ptaszka nie widać");
    }

    #[test]
    fn zly_kadr_nie_psuje_dymka() {
        let u = Uklad::nowy(1.0, &tresc(true, 0.0));
        let mut piksele = vec![0u32; (u.szer * u.wys) as usize];
        let zly = Kadr { piksele: vec![0; 10], szer: 64, wys: 36 };
        let krycie = rysuj(&mut piksele, &u, Znak::Ok, Some(&zly), false);
        let k = u.kadr.unwrap();
        let i = ((k.y + k.h / 2.0) as i32 * u.szer + (k.x + k.w / 2.0) as i32) as usize;
        assert_eq!(piksele[i], 0x000F_0F11);
        assert!(krycie[i] < 1.0);
    }

    #[test]
    fn dymek_z_przyciskiem_trafia_w_przycisk_i_krzyzyk() {
        for s in [1.0, 1.5, 2.0] {
            let t = Tresc { przycisk: Some(64.0 * s), ..tresc(false, 0.0) };
            let u = Uklad::nowy(s, &t);
            let (p, z) = (u.przycisk.unwrap(), u.zamknij.unwrap());
            // Wszystko mieści się w dymku i nie zachodzi na siebie
            assert!(u.tytul.x + u.tytul.w < p.x && p.x + p.w < z.x && z.x + z.w < u.szer as f32, "skala {s}");
            assert!(p.y > 0.0 && p.y + p.h < u.wys as f32 && z.y > 0.0 && z.y + z.h < u.wys as f32, "skala {s}");
            assert_eq!(u.trafienie(p.x + p.w / 2.0, p.y + p.h / 2.0), Wybor::Przycisk);
            assert_eq!(u.trafienie(z.x + z.w / 2.0, z.y + z.h / 2.0), Wybor::Zamknij);
            assert_eq!(u.trafienie(z.x - 2.0 * s, z.y + z.h / 2.0), Wybor::Zamknij, "obok „×” też zamyka");
            assert_eq!(u.trafienie(u.tytul.x + 5.0, u.tytul.y + 5.0), Wybor::Karta);
        }
        // Przycisk jest biały i nieprzezroczysty, środek „×” jasny
        let u = Uklad::nowy(1.0, &Tresc { przycisk: Some(64.0), ..tresc(false, 0.0) });
        let mut piksele = vec![0u32; (u.szer * u.wys) as usize];
        let krycie = rysuj(&mut piksele, &u, Znak::Nowosc, None, false);
        let (p, z) = (u.przycisk.unwrap(), u.zamknij.unwrap());
        let i = |x: f32, y: f32| (y as i32 * u.szer + x as i32) as usize;
        assert_eq!(piksele[i(p.x + 10.0, p.y + p.h / 2.0)], 0x00F2_F2F2);
        assert_eq!(krycie[i(p.x + 10.0, p.y + p.h / 2.0)], 1.0);
        assert!(piksele[i(z.x + z.w / 2.0, z.y + z.h / 2.0)] & 0xff > 120);
    }

    /// Obie klatki dymka (bez i z tłem czasu), pomnożone przez alfę jak w powiadomienie.rs.
    fn klatki(u: &Uklad, znak: Znak) -> (Vec<u32>, Vec<u32>) {
        let klatka = |tlo| {
            let mut p = vec![0u32; (u.szer * u.wys) as usize];
            let krycie = rysuj(&mut p, u, znak, Some(&kadr(u.s, 0x0080_8080)), tlo);
            p.iter()
                .zip(&krycie)
                .map(|(v, c)| {
                    let a = (c * 255.0) as u32;
                    let m = |x: u32| (x & 0xff) * a / 255;
                    (a << 24) | (m(v >> 16) << 16) | (m(v >> 8) << 8) | m(*v)
                })
                .collect::<Vec<_>>()
        };
        (klatka(false), klatka(true))
    }

    #[test]
    fn tlo_czasu_kurczy_sie_w_lewo() {
        let u = Uklad::nowy(1.0, &tresc(true, 26.0));
        let (bez, z) = klatki(&u, Znak::Ok);
        let mut wynik = vec![0u32; bez.len()];
        let y = 4; // nad kadrem i napisami: sama karta
        let zielone = |p: &[u32]| (0..u.szer).filter(|x| { let v = p[(y * u.szer + x) as usize]; (v >> 8 & 0xff) > (v >> 16 & 0xff) + 6 }).count() as i32;
        sklej(&mut wynik, &bez, &z, &u, Znak::Ok, 1.0);
        assert!(zielone(&wynik) > u.szer - 30, "pełne tło: {}", zielone(&wynik));
        sklej(&mut wynik, &bez, &z, &u, Znak::Ok, 0.5);
        assert!((zielone(&wynik) - u.szer / 2).abs() <= 16, "połowa: {}", zielone(&wynik));
        sklej(&mut wynik, &bez, &z, &u, Znak::Ok, 0.0);
        assert_eq!(wynik, bez);
        // Alfa nie zmienia się od tła czasu, a kadr wygląda tak samo z tłem i bez
        sklej(&mut wynik, &bez, &z, &u, Znak::Ok, 0.7);
        assert!(wynik.iter().zip(&bez).all(|(a, b)| a >> 24 == b >> 24));
        let k = u.kadr.unwrap();
        let i = ((k.y + k.h / 2.0) as i32 * u.szer + (k.x + 8.0) as i32) as usize;
        assert_eq!(bez[i], z[i]);
    }

    #[test]
    fn tlo_czasu_ma_kolor_stanu() {
        let u = Uklad::nowy(1.0, &tresc(false, 40.0));
        for znak in [Znak::Blad, Znak::Uwaga] {
            let (_, z) = klatki(&u, znak);
            let v = z[(4 * u.szer + u.szer - 30) as usize];
            assert!((v >> 16 & 0xff) > (v & 0xff) + 6, "{znak:?}: {v:#x}");
        }
    }
}
