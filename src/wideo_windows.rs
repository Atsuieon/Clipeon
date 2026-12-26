// Wideo na Windows: monitory (windows-capture, EnumDisplayDevices) i przechwytywanie Windows Graphics
// Capture dla drogi „Potok”. Podmoduł `wideo` — reszta nagrywania obrazu jest wspólna (wideo.rs).
use super::{Blad, InfoMonitora, OstatniaKlatka, Problem, Statystyki, dolicz, najkrotszy_odstep, numer_monitora, zglos_problem};
use crate::Zablokuj;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_capture::capture::{CaptureControl, Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl};
pub(super) use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings, MinimumUpdateIntervalSettings,
    SecondaryWindowSettings, Settings,
};

/// Krótka nazwa ekranu do paska i zasobnika, np. „Ekran 2” (pusta nazwa = główny monitor).
pub fn etykieta_ekranu(nazwa_urzadzenia: &str) -> String {
    let nazwa = if nazwa_urzadzenia.is_empty() {
        Monitor::primary().ok().and_then(|m| m.device_name().ok()).unwrap_or_default()
    } else {
        nazwa_urzadzenia.to_string()
    };
    match numer_monitora(&nazwa) {
        0 => "Ekran".to_string(),
        n => format!("Ekran {n}"),
    }
}

/// Stały identyfikator monitora (ścieżka urządzenia z identyfikatorem producenta i portu); nie zmienia
/// się, gdy Windows przenumeruje DISPLAYn po aktualizacji sterownika.
pub fn trwaly_id(nazwa_urzadzenia: &str) -> Option<String> {
    use windows::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW};
    const EDD_GET_DEVICE_INTERFACE_NAME: u32 = 1;
    let nazwa: Vec<u16> = nazwa_urzadzenia.encode_utf16().chain(std::iter::once(0)).collect();
    let mut dd = DISPLAY_DEVICEW { cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    unsafe {
        EnumDisplayDevicesW(windows::core::PCWSTR(nazwa.as_ptr()), 0, &mut dd, EDD_GET_DEVICE_INTERFACE_NAME)
            .ok()
            .ok()?;
    }
    let id = crate::tekst_utf16(&dd.DeviceID);
    (!id.is_empty()).then_some(id)
}

/// Monitory do wyboru w oknie.
pub fn monitory() -> Vec<InfoMonitora> {
    let glowny = Monitor::primary().ok().and_then(|m| m.device_name().ok());
    Monitor::enumerate()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|m| {
            let id = m.device_name().ok()?;
            let (w, h) = (m.width().ok()?, m.height().ok()?);
            let hz = m.refresh_rate().unwrap_or(0);
            let nazwa = m.name().unwrap_or_else(|_| id.trim_start_matches(r"\\.\").to_string());
            let jest_glowny = glowny.as_deref() == Some(id.as_str());
            let hdr = crate::karty::wyjscie_monitora(&id).is_some_and(|w| w.hdr);
            let opis = format!(
                "{nazwa} — {w}×{h}{}{}",
                if hz > 0 { format!(", {hz} Hz") } else { String::new() },
                if jest_glowny { " (główny)" } else { "" }
            );
            Some(InfoMonitora { numer: numer_monitora(&id), id, nazwa, szerokosc: w, wysokosc: h, hz, glowny: jest_glowny, hdr, opis })
        })
        .collect()
}

/// Monitor do nagrywania: najpierw po stałym identyfikatorze, potem po nazwie urządzenia, a gdy go
/// nie ma (odłączony) — główny. Zwraca też, czy to monitor zastępczy.
pub(super) fn znajdz_monitor(nazwa: &str, id: &str) -> Result<(Monitor, String, bool), Blad> {
    let wszystkie = Monitor::enumerate().unwrap_or_default();
    if !id.is_empty()
        && let Some(m) = wszystkie.iter().find(|m| m.device_name().ok().and_then(|n| trwaly_id(&n)).as_deref() == Some(id)) {
            return Ok((*m, m.device_name()?, false));
        }
    if !nazwa.is_empty()
        && let Some(m) = wszystkie.iter().find(|m| m.device_name().is_ok_and(|n| n == nazwa)) {
            return Ok((*m, nazwa.to_string(), false));
        }
    let m = Monitor::primary()?;
    let n = m.device_name()?;
    Ok((m, n, !nazwa.is_empty() || !id.is_empty()))
}

/// Czy wybrany monitor jest znów podłączony (gdy nagrywamy zastępczy).
pub fn monitor_wrocil(nazwa: &str, id: &str) -> bool {
    znajdz_monitor(nazwa, id).is_ok_and(|(_, _, zastepczy)| !zastepczy)
}

/// Które opcjonalne ustawienia przechwytywania obsługuje ten Windows (starsze wersje Windows 10
/// nie mają części z nich — wtedy zostawiamy domyślne zamiast przerywać nagrywanie).
pub(super) struct Mozliwosci {
    kursor: bool,
    pub(super) bez_ramki: bool,
    odstep_klatek: bool,
}

/// Sprawdzane raz na uruchomienie (Windows się w trakcie nie zmieni), bo pytają o to m.in. `Droga::z_ramka`
/// przy każdym odświeżeniu stanu.
pub(super) fn mozliwosci_przechwytywania() -> &'static Mozliwosci {
    static M: std::sync::OnceLock<Mozliwosci> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        let m = Mozliwosci {
            kursor: GraphicsCaptureApi::is_cursor_settings_supported().unwrap_or(false),
            bez_ramki: GraphicsCaptureApi::is_border_settings_supported().unwrap_or(false),
            odstep_klatek: GraphicsCaptureApi::is_minimum_update_interval_supported().unwrap_or(false),
        };
        let mut braki = Vec::new();
        if !m.bez_ramki {
            braki.push("wyłączanie żółtej ramki (nagrywanie działa, ramka może być widoczna)");
        }
        if !m.odstep_klatek {
            braki.push("ograniczanie liczby klatek z ekranu (Clipeon odrzuca nadmiarowe sam)");
        }
        if !m.kursor {
            braki.push("wybór kursora");
        }
        if !braki.is_empty() {
            crate::dziennik::info(&format!("Ten Windows nie obsługuje: {} — używam ustawień domyślnych", braki.join(", ")));
        }
        m
    })
}

pub(super) struct Przechwyt {
    wspolna: Arc<Mutex<OstatniaKlatka>>,
    rozmiar: (u32, u32),
    /// Własny bufor klatki: kopiujemy do niego poza blokadą, a z wątkiem taktującym tylko się zamieniamy
    wlasna: Vec<u8>,
    tymczasowy: Vec<u8>,
    problem: Problem,
    statystyki: Arc<Statystyki>,
    /// Gdy Windows nie umie ograniczać klatek (przed 11 24H2), odrzucamy nadmiarowe sami — przed
    /// kosztownym kopiowaniem z karty
    min_odstep: Option<Duration>,
    ostatnia: Option<Instant>,
}

type FlagiPrzechwytu = (Arc<Mutex<OstatniaKlatka>>, (u32, u32), Problem, Arc<Statystyki>, Option<Duration>);

impl GraphicsCaptureApiHandler for Przechwyt {
    type Flags = FlagiPrzechwytu;
    type Error = Blad;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let (wspolna, rozmiar, problem, statystyki, min_odstep) = ctx.flags;
        Ok(Self { wspolna, rozmiar, wlasna: Vec::new(), tymczasowy: Vec::new(), problem, statystyki, min_odstep, ostatnia: None })
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        zglos_problem(&self.problem, "przechwytywanie ekranu zostało przerwane przez system".into());
        Ok(())
    }

    fn on_frame_arrived(&mut self, frame: &mut Frame, _: InternalCaptureControl) -> Result<(), Self::Error> {
        if let (Some(min), Some(t)) = (self.min_odstep, self.ostatnia)
            && t.elapsed() < min {
                dolicz(&self.statystyki.pominiete, 1);
                return Ok(());
            }
        self.ostatnia = Some(Instant::now());
        let bufor = frame.buffer()?;
        // Zmiana rozdzielczości: enkoder ma stały rozmiar — zgłaszamy, strażnik uruchomi nagrywanie od nowa
        if (bufor.width(), bufor.height()) != self.rozmiar {
            zglos_problem(&self.problem, format!("rozdzielczość ekranu zmieniła się na {}x{}", bufor.width(), bufor.height()));
            return Ok(());
        }
        let piksele = bufor.as_nopadding_buffer(&mut self.tymczasowy);
        self.wlasna.clear();
        self.wlasna.extend_from_slice(piksele);
        {
            let mut w = self.wspolna.zablokuj();
            std::mem::swap(&mut w.piksele, &mut self.wlasna);
            w.nowa = true;
        }
        dolicz(&self.statystyki.przechwycone, 1);
        Ok(())
    }
}

/// Uchwyt do zatrzymania wątku przechwytywania Windows Graphics Capture.
pub(super) type Sterowanie = CaptureControl<Przechwyt, Blad>;

pub(super) fn uruchom_przechwyt(
    monitor: &Monitor,
    rozmiar: (u32, u32),
    fps: u32,
    problem: &Problem,
    statystyki: &Arc<Statystyki>,
) -> Result<(Sterowanie, Arc<Mutex<OstatniaKlatka>>), Blad> {
    let rozmiar_klatki = (rozmiar.0 * rozmiar.1 * 4) as usize;
    let wspolna = Arc::new(Mutex::new(OstatniaKlatka { piksele: vec![0; rozmiar_klatki], nowa: false }));
    let mozliwosci = mozliwosci_przechwytywania();
    let ustawienia = Settings::new(
        *monitor,
        if mozliwosci.kursor { CursorCaptureSettings::WithCursor } else { CursorCaptureSettings::Default },
        // Starszy Windows 10 nie pozwala wyłączyć ramki — wtedy nagrywamy z ramką zamiast przerywać
        if mozliwosci.bez_ramki { DrawBorderSettings::WithoutBorder } else { DrawBorderSettings::Default },
        SecondaryWindowSettings::Default,
        // Nie potrzebujemy klatek częściej niż nasze FPS (Windows 11 24H2+; wcześniej odrzucamy je sami)
        if mozliwosci.odstep_klatek {
            MinimumUpdateIntervalSettings::Custom(najkrotszy_odstep(fps))
        } else {
            MinimumUpdateIntervalSettings::Default
        },
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        (
            wspolna.clone(),
            rozmiar,
            problem.clone(),
            statystyki.clone(),
            (!mozliwosci.odstep_klatek).then(|| najkrotszy_odstep(fps)),
        ),
    );
    let sterowanie = Przechwyt::start_free_threaded(ustawienia)?;
    Ok((sterowanie, wspolna))
}

/// Pozycja kursora w klatce nagrywanego monitora (klatka `rozmiar` = cały monitor), albo None, gdy kursor
/// jest na innym monitorze.
pub(super) fn kursor_w_klatce(nazwa_monitora: &str, (w, h): (u32, u32)) -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFOEXW, MonitorFromPoint};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    unsafe {
        let mut k = POINT::default();
        GetCursorPos(&mut k).ok()?;
        let uchwyt = MonitorFromPoint(k, MONITOR_DEFAULTTONULL);
        if uchwyt.is_invalid() {
            return None;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(uchwyt, &mut info as *mut _ as *mut _).as_bool() {
            return None;
        }
        if !crate::tekst_utf16(&info.szDevice).eq_ignore_ascii_case(nazwa_monitora) {
            return None;
        }
        let r = info.monitorInfo.rcMonitor;
        let (mw, mh) = ((r.right - r.left).max(1) as i64, (r.bottom - r.top).max(1) as i64);
        Some((((k.x - r.left) as i64 * w as i64 / mw) as i32, ((k.y - r.top) as i64 * h as i64 / mh) as i32))
    }
}
