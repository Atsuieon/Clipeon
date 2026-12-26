// macOS: monitory (CoreGraphics) i przechwytywanie ekranu ScreenCaptureKit dla drogi „Potok”
// (podmoduł `wideo`). Klatki BGRA trafiają do `OstatniaKlatka` tak jak z Windows Graphics Capture;
// reszta nagrywania (enkoder VideoToolbox w ffmpeg, bufor, zapis) jest wspólna.
use super::{Blad, InfoMonitora, OstatniaKlatka, Problem, Statystyki, dolicz, numer_monitora, zglos_problem};
use crate::Zablokuj;
use crate::sck;
use objc2_core_graphics::{
    CGDirectDisplayID, CGDisplayCopyDisplayMode, CGDisplayIsBuiltin, CGDisplayIsMain, CGDisplayMode, CGDisplayModelNumber,
    CGDisplayPixelsHigh, CGDisplayPixelsWide, CGDisplaySerialNumber, CGDisplayVendorNumber, CGGetActiveDisplayList, CGMainDisplayID,
};
use objc2_core_video::{
    CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
};
use std::sync::{Arc, Mutex};

/// Najwyższy nagrywany obraz. Ekrany Retina mają 2× więcej pikseli niż punktów (np. 3024×1964 w MacBooku
/// Pro 14″); klatki idą do enkodera przez pamięć, więc większy ekran zmniejsza już ScreenCaptureKit
/// (na karcie, prawie za darmo) — z zachowaniem proporcji.
const MAKS_WYSOKOSC: u32 = 1440;

/// Monitor do nagrywania i rozmiar, w jakim go nagrywamy.
pub(super) struct Monitor {
    id: CGDirectDisplayID,
    w: u32,
    h: u32,
}

impl Monitor {
    fn nowy(id: CGDirectDisplayID) -> Monitor {
        let (w, h) = rozmiar_nagrania(piksele(id));
        Monitor { id, w, h }
    }

    pub(super) fn width(&self) -> Result<u32, Blad> {
        Ok(self.w)
    }

    pub(super) fn height(&self) -> Result<u32, Blad> {
        Ok(self.h)
    }
}

/// Prawdziwa rozdzielczość ekranu w pikselach (na Retinie większa niż w punktach).
fn piksele(id: CGDirectDisplayID) -> (u32, u32) {
    let tryb = CGDisplayCopyDisplayMode(id);
    let (w, h) = (CGDisplayMode::pixel_width(tryb.as_deref()), CGDisplayMode::pixel_height(tryb.as_deref()));
    if w > 0 && h > 0 { (w as u32, h as u32) } else { (CGDisplayPixelsWide(id) as u32, CGDisplayPixelsHigh(id) as u32) }
}

/// Rozmiar nagrania: ekran zmniejszony do MAKS_WYSOKOSC, parzyste wymiary.
fn rozmiar_nagrania((w, h): (u32, u32)) -> (u32, u32) {
    let (w, h) = (w.max(2), h.max(2));
    if h <= MAKS_WYSOKOSC {
        return (w & !1, h & !1);
    }
    let w2 = (w as u64 * MAKS_WYSOKOSC as u64 / h as u64) as u32;
    (w2.max(2) & !1, MAKS_WYSOKOSC)
}

fn odswiezanie(id: CGDirectDisplayID) -> u32 {
    let tryb = CGDisplayCopyDisplayMode(id);
    CGDisplayMode::refresh_rate(tryb.as_deref()).round() as u32
}

/// Aktywne ekrany, główny pierwszy. Nazwa urządzenia to „DISPLAYn” (n od 1, jak na Windows), żeby
/// ustawienia i etykiety działały tak samo.
fn ekrany() -> Vec<CGDirectDisplayID> {
    let mut lista = [0 as CGDirectDisplayID; 16];
    let mut ile = 0u32;
    let wynik = unsafe { CGGetActiveDisplayList(lista.len() as u32, lista.as_mut_ptr(), &mut ile) };
    if wynik.0 != 0 {
        return vec![CGMainDisplayID()];
    }
    let mut l: Vec<_> = lista[..ile as usize].to_vec();
    let glowny = CGMainDisplayID();
    l.sort_by_key(|id| *id != glowny);
    l
}

fn nazwa_urzadzenia(indeks: usize) -> String {
    format!("DISPLAY{}", indeks + 1)
}

fn id_po_nazwie(nazwa: &str) -> Option<CGDirectDisplayID> {
    let n = numer_monitora(nazwa) as usize;
    if n == 0 {
        return None;
    }
    ekrany().get(n - 1).copied()
}

/// Krótka nazwa ekranu do paska i menu, np. „Ekran 2” (pusta nazwa = główny monitor).
pub fn etykieta_ekranu(nazwa_urzadzenia: &str) -> String {
    match numer_monitora(nazwa_urzadzenia) {
        0 | 1 => "Ekran".to_string(),
        n => format!("Ekran {n}"),
    }
}

fn staly_id(id: CGDirectDisplayID) -> String {
    format!("mac:{:x}-{:x}-{:x}", CGDisplayVendorNumber(id), CGDisplayModelNumber(id), CGDisplaySerialNumber(id))
}

/// Stały identyfikator monitora (producent, model, numer seryjny) — nie zmienia się po przestawieniu ekranów.
pub fn trwaly_id(nazwa_urzadzenia: &str) -> Option<String> {
    id_po_nazwie(nazwa_urzadzenia).map(staly_id)
}

/// Monitory do wyboru w oknie.
pub fn monitory() -> Vec<InfoMonitora> {
    ekrany()
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            let nazwa_urz = nazwa_urzadzenia(i);
            let (w, h) = piksele(id);
            let hz = odswiezanie(id);
            let glowny = CGDisplayIsMain(id);
            let nazwa = if CGDisplayIsBuiltin(id) { "Wbudowany ekran".to_string() } else { format!("Monitor {}", i + 1) };
            let opis = format!(
                "{nazwa} — {w}×{h}{}{}",
                if hz > 0 { format!(", {hz} Hz") } else { String::new() },
                if glowny { " (główny)" } else { "" }
            );
            InfoMonitora { numer: i as u32 + 1, id: nazwa_urz, nazwa, szerokosc: w, wysokosc: h, hz, glowny, hdr: false, opis }
        })
        .collect()
}

/// Monitor do nagrywania: po stałym identyfikatorze, po nazwie, a gdy go nie ma — główny.
/// Zwraca też, czy to monitor zastępczy.
pub(super) fn znajdz_monitor(nazwa: &str, id: &str) -> Result<(Monitor, String, bool), Blad> {
    let wszystkie = ekrany();
    if !id.is_empty()
        && let Some(i) = wszystkie.iter().position(|e| staly_id(*e) == id)
    {
        return Ok((Monitor::nowy(wszystkie[i]), nazwa_urzadzenia(i), false));
    }
    if !nazwa.is_empty()
        && let Some(e) = id_po_nazwie(nazwa)
    {
        return Ok((Monitor::nowy(e), nazwa.to_string(), false));
    }
    let glowny = wszystkie.first().copied().unwrap_or_else(|| CGMainDisplayID());
    Ok((Monitor::nowy(glowny), nazwa_urzadzenia(0), !nazwa.is_empty() || !id.is_empty()))
}

/// Czy wybrany monitor jest znów podłączony (gdy nagrywamy zastępczy).
pub fn monitor_wrocil(nazwa: &str, id: &str) -> bool {
    znajdz_monitor(nazwa, id).is_ok_and(|(_, _, zastepczy)| !zastepczy)
}

/// Co umie przechwytywanie w tym systemie. macOS nie rysuje żółtej ramki.
pub(super) struct Mozliwosci {
    pub(super) bez_ramki: bool,
}

pub(super) fn mozliwosci_przechwytywania() -> &'static Mozliwosci {
    &Mozliwosci { bez_ramki: true }
}

/// Uchwyt do zatrzymania przechwytywania.
pub(super) struct Sterowanie(sck::Strumien);

impl Sterowanie {
    pub(super) fn stop(self) -> Result<(), Blad> {
        self.0.zatrzymaj().map_err(Blad::from)
    }
}

/// Kopiuje klatkę z pamięci ScreenCaptureKit (wiersze mogą mieć zapas na końcu) do ciągłego bufora w×h×4.
fn kopiuj_klatke(obraz: &objc2_core_video::CVPixelBuffer, rozmiar: (u32, u32), cel: &mut Vec<u8>) -> bool {
    let (w, h) = (CVPixelBufferGetWidth(obraz), CVPixelBufferGetHeight(obraz));
    if (w as u32, h as u32) != rozmiar {
        return false;
    }
    if unsafe { CVPixelBufferLockBaseAddress(obraz, CVPixelBufferLockFlags::ReadOnly) } != 0 {
        return false;
    }
    let baza = CVPixelBufferGetBaseAddress(obraz) as *const u8;
    let na_wiersz = CVPixelBufferGetBytesPerRow(obraz);
    let wiersz = w * 4;
    let ok = !baza.is_null() && na_wiersz >= wiersz;
    if ok {
        cel.clear();
        cel.reserve(wiersz * h);
        for y in 0..h {
            let zrodlo = unsafe { std::slice::from_raw_parts(baza.add(y * na_wiersz), wiersz) };
            cel.extend_from_slice(zrodlo);
        }
    }
    unsafe { CVPixelBufferUnlockBaseAddress(obraz, CVPixelBufferLockFlags::ReadOnly) };
    ok
}

pub(super) fn uruchom_przechwyt(
    monitor: &Monitor,
    rozmiar: (u32, u32),
    fps: u32,
    problem: &Problem,
    statystyki: &Arc<Statystyki>,
) -> Result<(Sterowanie, Arc<Mutex<OstatniaKlatka>>), Blad> {
    let rozmiar_klatki = (rozmiar.0 * rozmiar.1 * 4) as usize;
    let wspolna = Arc::new(Mutex::new(OstatniaKlatka { piksele: vec![0; rozmiar_klatki], nowa: false }));
    let zawartosc = sck::Zawartosc::pobierz()?;
    let ekran = zawartosc.ekran(monitor.id).ok_or("macOS nie widzi wybranego ekranu (odłączony?)")?;
    // Bez okien samego Clipeona (dymek „Klip zapisany” nie trafia do klipów)
    let filtr = sck::filtr_bez(&ekran, &zawartosc.aplikacje(&[std::process::id() as i32]));
    let konfiguracja = sck::konfiguracja(rozmiar.0, rozmiar.1, fps, true, false);

    let (wspolna_k, statystyki_k, problem_k) = (wspolna.clone(), statystyki.clone(), problem.clone());
    // Własny bufor klatki: kopiujemy do niego poza blokadą, a z wątkiem taktującym tylko się zamieniamy
    let wlasna = Mutex::new(Vec::<u8>::with_capacity(rozmiar_klatki));
    let zle_klatki = std::sync::atomic::AtomicU32::new(0);
    let obraz: sck::Odbiorca = Box::new(move |probka| {
        // Klatki bez obrazu (ekran się nie zmienił) pomijamy — wątek taktujący powtórzy poprzednią
        let Some(obraz) = (unsafe { probka.image_buffer() }) else { return };
        let mut wlasna = wlasna.zablokuj();
        if !kopiuj_klatke(&obraz, rozmiar, &mut wlasna) {
            // Rozmiar ustala konfiguracja strumienia, więc to rzadkość (np. chwila zmiany trybu ekranu)
            if zle_klatki.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 30 {
                zglos_problem(&problem_k, "ekran przysyła klatki o innym rozmiarze — zmieniono rozdzielczość?".into());
            }
            return;
        }
        {
            let mut w = wspolna_k.zablokuj();
            std::mem::swap(&mut w.piksele, &mut *wlasna);
            w.nowa = true;
        }
        dolicz(&statystyki_k.przechwycone, 1);
    });
    let problem_konca = problem.clone();
    let strumien = sck::Strumien::uruchom("ekran", &filtr, &konfiguracja, Some(obraz), None, move |opis| {
        zglos_problem(&problem_konca, format!("przechwytywanie ekranu zostało przerwane przez system: {opis}"))
    })?;
    Ok((Sterowanie(strumien), wspolna))
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn retina_zmniejszona_z_zachowaniem_proporcji() {
        assert_eq!(rozmiar_nagrania((1920, 1080)), (1920, 1080));
        assert_eq!(rozmiar_nagrania((3024, 1964)), (2216, 1440));
        assert_eq!(rozmiar_nagrania((5120, 2880)), (2560, 1440));
        assert_eq!(rozmiar_nagrania((1511, 981)), (1510, 980));
    }
}

/// Pozycja kursora w klatce — na macOS ScreenCaptureKit nie oceniamy jej (czerń liczona bez wyjątków).
pub(super) fn kursor_w_klatce(_nazwa_monitora: &str, _rozmiar: (u32, u32)) -> Option<(i32, i32)> {
    None
}
