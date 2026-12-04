// macOS: dymek w prawym górnym rogu ekranu z grą — natywny panel AppKit (NSPanel), jak okno GDI na Windows.
// Kartę, kadr z klipu i kropkę stanu rysuje rysunek_dymka.rs (wspólny z Windows), napisy to etykiety
// AppKit. Panel jest nad grą także na pełnym ekranie (wszystkie przestrzenie, poziom paska stanu), nie
// zabiera fokusu (panel bez aktywacji), mysz przechodzi do gry, chyba że dymek ma akcję po kliknięciu.
// Nie trafia do nagrań (sharingType = none; ScreenCaptureKit i tak pomija okna Clipeona).
pub use crate::rysunek_dymka::{Kadr, Wybor, czas, rozmiar_kadru};
use crate::rysunek_dymka::{Prostokat, Uklad, rysuj};
use dispatch2::DispatchQueue;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly};
use objc2::rc::Retained;
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSFont, NSFontWeightMedium, NSFontWeightRegular, NSFontWeightSemibold, NSImage,
    NSImageView, NSLineBreakMode, NSPanel, NSTextAlignment, NSTextField, NSView, NSWindowCollectionBehavior,
    NSWindowSharingType, NSWindowStyleMask,
};
use objc2_core_foundation::{CFData, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo};
use objc2_foundation::NSString;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Numer bieżącego dymka; starszy znika, gdy pojawi się nowszy.
static NUMER: AtomicU64 = AtomicU64::new(0);

/// Ostatnio zamówiony dymek (patrz powiadomienie.rs dla Windows).
static ZAMOWIONY: AtomicU64 = AtomicU64::new(0);

/// Chowa bieżący dymek (np. alarm, gdy problem minął).
pub fn ukryj() {
    ZAMOWIONY.fetch_add(1, Ordering::SeqCst);
    NUMER.fetch_add(1, Ordering::SeqCst);
}

/// Rezerwuje miejsce w kolejce dymków; wywołać od razu przy zdarzeniu, zanim zacznie się coś długiego.
pub fn zamow() -> u64 {
    ZAMOWIONY.fetch_add(1, Ordering::SeqCst) + 1
}

/// Czy zamówiony dymek jest wciąż najnowszy?
pub fn aktualny(zamowienie: u64) -> bool {
    ZAMOWIONY.load(Ordering::SeqCst) == zamowienie
}

/// Prawy górny róg monitora (piksele fizyczne, jak podaje Tauri) i skala ekranu (2 na Retinie).
pub struct Miejsce {
    pub prawa: i32,
    pub gora: i32,
    pub skala: f32,
}

thread_local! {
    /// Otwarte panele (tylko w wątku głównym): numer dymka → panel
    static PANELE: RefCell<HashMap<u64, Retained<NSPanel>>> = RefCell::new(HashMap::new());
}

/// Pokazuje dymek (blokuje bieżący wątek do jego zniknięcia — wywoływać z osobnego wątku).
pub fn pokaz(
    miejsce: Miejsce,
    tytul: &str,
    opis: &str,
    blad: bool,
    trwale: bool,
    klik: Option<Box<dyn FnOnce() + Send>>,
    kadr: Option<Kadr>,
) {
    let klik = klik.map(|k| Box::new(move |_: Wybor| k()) as Box<dyn FnOnce(Wybor) + Send>);
    pokaz_wewn(miejsce, tytul, opis, blad, if trwale { f32::INFINITY } else { 2.0 }, klik, kadr, None);
}

/// Dymek z białym przyciskiem (np. „Aktualizuj”) i „×”: wisi `sekundy` albo do kliknięcia.
pub fn pokaz_z_przyciskiem(miejsce: Miejsce, tytul: &str, opis: &str, przycisk: &str, sekundy: f32, klik: Box<dyn FnOnce(Wybor) + Send>) {
    pokaz_wewn(miejsce, tytul, opis, false, sekundy, Some(klik), None, Some(przycisk));
}

/// Napis na dymku: tekst, prostokąt (piksele dymka, od góry), rozmiar czcionki (pt), grubość, jasność, środek.
struct Napis {
    tekst: String,
    gdzie: Prostokat,
    rozmiar: f64,
    gruby: u8,
    jasnosc: f64,
    srodek: bool,
}

/// Wszystko, co wątek główny potrzebuje do zbudowania panelu.
struct Wyglad {
    numer: u64,
    /// Lewy dolny róg i rozmiar w punktach (układ współrzędnych AppKit: od dołu głównego ekranu)
    ramka: CGRect,
    szer: usize,
    wys: usize,
    rgba: Vec<u8>,
    s: f64,
    napisy: Vec<Napis>,
    klikalny: bool,
}

#[allow(clippy::too_many_arguments)]
fn pokaz_wewn(
    miejsce: Miejsce,
    tytul: &str,
    opis: &str,
    blad: bool,
    postoj: f32,
    klik: Option<Box<dyn FnOnce(Wybor) + Send>>,
    kadr: Option<Kadr>,
    przycisk: Option<&str>,
) {
    let numer = NUMER.fetch_add(1, Ordering::SeqCst) + 1;
    let s = miejsce.skala.max(1.0);
    let mut uklad = if przycisk.is_some() { Uklad::z_przyciskiem(s) } else { Uklad::nowy(s, kadr.is_some(), !opis.is_empty()) };
    if let Some(k) = &kadr {
        // Szerokość cyfr czcionki systemowej 10,5 pt ≈ 6,3 pt na znak
        uklad.plakietka(k.dlugosc.chars().count() as f32 * 6.3 * s);
    }
    let (szer, wys) = (uklad.szer as usize, uklad.wys as usize);
    let akcent = if blad { crate::ikona::CZERWONY } else { crate::ikona::ZIELONY };
    let mut piksele = vec![0u32; szer * wys];
    let krycie = rysuj(&mut piksele, &uklad, akcent, kadr.as_ref());
    // RGBA z alfą przemnożoną (tak chce CoreGraphics)
    let mut rgba = Vec::with_capacity(szer * wys * 4);
    for (p, a) in piksele.iter().zip(&krycie) {
        let m = |kanal: u32| (((p >> kanal) & 0xff) as f32 * a).round() as u8;
        rgba.extend_from_slice(&[m(16), m(8), m(0), (a * 255.0).round() as u8]);
    }

    let mut napisy = vec![Napis {
        tekst: tytul.to_string(),
        gdzie: uklad.tytul,
        rozmiar: if kadr.is_some() { 13.0 } else { 14.0 },
        gruby: 2,
        jasnosc: 0.96,
        srodek: false,
    }];
    if !opis.is_empty() {
        napisy.push(Napis { tekst: opis.to_string(), gdzie: uklad.opis, rozmiar: 12.0, gruby: 0, jasnosc: 0.62, srodek: false });
    }
    if let (Some(k), Some(p)) = (&kadr, uklad.plakietka) {
        napisy.push(Napis { tekst: k.dlugosc.clone(), gdzie: p, rozmiar: 10.5, gruby: 2, jasnosc: 1.0, srodek: true });
    }
    if let (Some(t), Some(p)) = (przycisk, uklad.przycisk) {
        napisy.push(Napis { tekst: t.to_string(), gdzie: p, rozmiar: 13.0, gruby: 1, jasnosc: 0.06, srodek: true });
    }

    // Miejsce w punktach: Tauri podaje piksele od lewego górnego rogu głównego ekranu, AppKit liczy
    // punkty od jego lewego dolnego rogu
    let (w_pt, h_pt) = (szer as f64 / s as f64, wys as f64 / s as f64);
    let prawa = miejsce.prawa as f64 / s as f64;
    let gora = miejsce.gora as f64 / s as f64;
    let wysokosc_glownego = objc2_core_graphics::CGDisplayBounds(objc2_core_graphics::CGMainDisplayID()).size.height;
    let ramka = CGRect {
        origin: CGPoint { x: prawa - w_pt - 14.0, y: wysokosc_glownego - (gora + 14.0) - h_pt },
        size: CGSize { width: w_pt, height: h_pt },
    };
    let wyglad = Wyglad { numer, ramka, szer, wys, rgba, s: s as f64, napisy, klikalny: klik.is_some() };
    DispatchQueue::main().exec_async(move || {
        // SAFETY: kolejka główna działa w wątku głównym
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        if NUMER.load(Ordering::SeqCst) != wyglad.numer {
            return;
        }
        if let Some(panel) = zbuduj(&wyglad, mtm) {
            // Starsze dymki znikają od razu
            PANELE.with(|p| {
                let mut p = p.borrow_mut();
                for (_, stary) in p.drain() {
                    stary.orderOut(None);
                }
                p.insert(wyglad.numer, panel);
            });
        }
    });

    // Pojawianie się, czekanie i znikanie liczymy w tym wątku; panel zmienia wątek główny
    let ustaw_krycie = move |a: f64| {
        DispatchQueue::main().exec_async(move || {
            PANELE.with(|p| {
                if let Some(panel) = p.borrow().get(&numer) {
                    panel.setAlphaValue(a);
                }
            })
        })
    };
    const KROKI: u32 = 8;
    for i in 1..=KROKI {
        ustaw_krycie(i as f64 / KROKI as f64);
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut start = Instant::now();
    let mut klik = klik;
    let mut wcisniety = NSEvent::pressedMouseButtons() & 1 != 0;
    let mut wybor = None;
    while NUMER.load(Ordering::SeqCst) == numer && start.elapsed().as_secs_f32() < postoj {
        std::thread::sleep(Duration::from_millis(25));
        if klik.is_none() {
            continue;
        }
        let m = NSEvent::mouseLocation();
        let (x, y) = (m.x - ramka.origin.x, ramka.origin.y + ramka.size.height - m.y);
        let nad_dymkiem = (0.0..ramka.size.width).contains(&x) && (0.0..ramka.size.height).contains(&y);
        // Dopóki kursor jest nad klikalnym dymkiem, dymek nie znika
        if nad_dymkiem {
            start = Instant::now();
        }
        // Kliknięcie: przycisk myszy wciśnięty nad dymkiem
        let teraz = NSEvent::pressedMouseButtons() & 1 != 0;
        if teraz && !wcisniety && nad_dymkiem {
            wybor = Some(uklad.trafienie(x as f32 * s, y as f32 * s));
            break;
        }
        wcisniety = teraz;
    }
    for i in (0..KROKI).rev() {
        ustaw_krycie(i as f64 / KROKI as f64);
        std::thread::sleep(Duration::from_millis(20));
    }
    DispatchQueue::main().exec_async(move || {
        PANELE.with(|p| {
            if let Some(panel) = p.borrow_mut().remove(&numer) {
                panel.orderOut(None);
            }
        })
    });
    if let (Some(w), Some(k)) = (wybor, klik.take()) {
        k(w);
    }
}

/// Panel dymka z obrazkiem karty i napisami (wątek główny).
fn zbuduj(w: &Wyglad, mtm: MainThreadMarker) -> Option<Retained<NSPanel>> {
    let dane = CFData::from_bytes(&w.rgba);
    let dostawca = CGDataProvider::with_cf_data(Some(&dane))?;
    let przestrzen = CGColorSpace::new_device_rgb()?;
    let obraz = unsafe {
        CGImage::new(
            w.szer,
            w.wys,
            8,
            32,
            w.szer * 4,
            Some(&przestrzen),
            CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0),
            Some(&dostawca),
            std::ptr::null(),
            false,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }?;
    let rozmiar = w.ramka.size;
    let obrazek = NSImage::initWithCGImage_size(NSImage::alloc(), &obraz, rozmiar);
    let wnetrze = CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: rozmiar };

    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        w.ramka,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setAlphaValue(0.0);
    // Ponad oknami gier na pełnym ekranie (poziom paska stanu) i na każdej przestrzeni
    panel.setLevel(objc2_app_kit::NSStatusWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    panel.setIgnoresMouseEvents(!w.klikalny);
    panel.setSharingType(NSWindowSharingType::None);

    let widok = NSView::initWithFrame(NSView::alloc(mtm), wnetrze);
    let karta = NSImageView::imageViewWithImage(&obrazek, mtm);
    karta.setFrame(wnetrze);
    widok.addSubview(&karta);
    for n in &w.napisy {
        let pole = NSTextField::labelWithString(&NSString::from_str(&n.tekst), mtm);
        let waga = unsafe {
            match n.gruby {
                0 => NSFontWeightRegular,
                1 => NSFontWeightMedium,
                _ => NSFontWeightSemibold,
            }
        };
        let czcionka = if n.srodek {
            NSFont::monospacedDigitSystemFontOfSize_weight(n.rozmiar, waga)
        } else {
            NSFont::systemFontOfSize_weight(n.rozmiar, waga)
        };
        pole.setFont(Some(&czcionka));
        pole.setTextColor(Some(&NSColor::colorWithWhite_alpha(n.jasnosc, 1.0)));
        pole.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
        if n.srodek {
            pole.setAlignment(NSTextAlignment::Center);
        }
        // Prostokąt z rysunku (piksele od góry) → punkty od dołu; napis wyśrodkowany w pionie
        let wysokosc_pola = (n.rozmiar * 1.3).ceil();
        let (x, y, szer, wys) = (n.gdzie.x as f64 / w.s, n.gdzie.y as f64 / w.s, n.gdzie.w as f64 / w.s, n.gdzie.h as f64 / w.s);
        let gora = y + (wys - wysokosc_pola) / 2.0;
        pole.setFrame(CGRect {
            origin: CGPoint { x, y: rozmiar.height - gora - wysokosc_pola },
            size: CGSize { width: szer, height: wysokosc_pola },
        });
        widok.addSubview(&pole);
    }
    panel.setContentView(Some(&widok));
    panel.orderFrontRegardless();
    Some(panel)
}
