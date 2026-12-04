// macOS: ScreenCaptureKit — wspólna obsługa strumienia (obraz ekranu w `wideo`, dźwięk w `audio`).
// macOS 13+. Pierwsze użycie pokazuje systemową prośbę o zgodę na nagrywanie ekranu.
use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_core_media::CMSampleBuffer;
use objc2_foundation::{NSArray, NSError};
use objc2_screen_capture_kit::{
    SCContentFilter, SCDisplay, SCRunningApplication, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamDelegate,
    SCStreamOutput, SCStreamOutputType,
};
use std::sync::mpsc;
use std::time::Duration;

/// Odbiorca próbek (obrazu albo dźwięku); wołany na kolejce strumienia.
pub type Odbiorca = Box<dyn Fn(&CMSampleBuffer) + Send + Sync>;

/// Kod błędu ScreenCaptureKit „użytkownik nie dał zgody” (SCStreamErrorUserDeclined).
const BRAK_ZGODY: isize = -3801;

/// Komunikat dla użytkownika, gdy macOS nie pozwala nagrywać ekranu.
pub const OPIS_BRAKU_ZGODY: &str = "Clipeon nie ma zgody na nagrywanie ekranu. Włącz go w Ustawieniach systemowych → \
     Prywatność i ochrona → Nagrywanie ekranu i dźwięku z systemu, a potem uruchom Clipeona ponownie.";

pub struct Ivars {
    obraz: Option<Odbiorca>,
    dzwiek: Option<Odbiorca>,
    koniec: Box<dyn Fn(String) + Send + Sync>,
}

define_class!(
    // SAFETY: NSObject nie ma wymagań dla podklas, a Wyjscie nie implementuje Drop.
    #[unsafe(super(NSObject))]
    #[name = "ClipeonWyjscieStrumienia"]
    #[ivars = Ivars]
    struct Wyjscie;

    unsafe impl NSObjectProtocol for Wyjscie {}

    unsafe impl SCStreamOutput for Wyjscie {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn odebrane(&self, _strumien: &SCStream, probka: &CMSampleBuffer, typ: SCStreamOutputType) {
            let odbiorca = if typ == SCStreamOutputType::Screen {
                &self.ivars().obraz
            } else if typ == SCStreamOutputType::Audio {
                &self.ivars().dzwiek
            } else {
                return;
            };
            if let Some(f) = odbiorca {
                f(probka);
            }
        }
    }

    unsafe impl SCStreamDelegate for Wyjscie {
        #[unsafe(method(stream:didStopWithError:))]
        fn zatrzymany(&self, _strumien: &SCStream, blad: &NSError) {
            (self.ivars().koniec)(opis_bledu(blad));
        }
    }
);

impl Wyjscie {
    fn nowe(ivars: Ivars) -> Retained<Self> {
        let this = Self::alloc().set_ivars(ivars);
        unsafe { msg_send![super(this), init] }
    }
}

/// Opis błędu ScreenCaptureKit dla użytkownika.
pub fn opis_bledu(blad: &NSError) -> String {
    if blad.code() == BRAK_ZGODY {
        return OPIS_BRAKU_ZGODY.to_string();
    }
    format!("{} (kod {})", blad.localizedDescription(), blad.code())
}

fn opis_wskaznika(blad: *mut NSError) -> String {
    match unsafe { blad.as_ref() } {
        Some(b) => opis_bledu(b),
        None => "nieznany błąd ScreenCaptureKit".into(),
    }
}

/// Czeka na wynik z bloku zwrotnego (ScreenCaptureKit odpowiada na swojej kolejce).
fn czekaj<T>(rx: mpsc::Receiver<Result<T, String>>, co: &str) -> Result<T, String> {
    rx.recv_timeout(Duration::from_secs(10)).map_err(|_| format!("macOS nie odpowiedział na czas ({co})"))?
}

/// Ekrany i aplikacje, które można nagrywać. Przy pierwszym wywołaniu macOS pyta o zgodę.
pub struct Zawartosc(Retained<SCShareableContent>);

// SCShareableContent to niezmienny opis ekranów i aplikacji — bezpieczny w innych wątkach
unsafe impl Send for Zawartosc {}

impl Zawartosc {
    pub fn pobierz() -> Result<Zawartosc, String> {
        let (tx, rx) = mpsc::sync_channel(1);
        let blok = RcBlock::new(move |z: *mut SCShareableContent, e: *mut NSError| {
            let wynik = match unsafe { Retained::retain(z) } {
                Some(z) => Ok(Zawartosc(z)),
                None => Err(opis_wskaznika(e)),
            };
            let _ = tx.try_send(wynik);
        });
        unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&blok) };
        czekaj(rx, "lista ekranów")
    }

    pub fn ekran(&self, id: u32) -> Option<Retained<SCDisplay>> {
        unsafe { self.0.displays() }.iter().find(|d| unsafe { d.displayID() } == id)
    }

    /// Aplikacje o podanych numerach procesów (te, które mają okna albo dźwięk).
    pub fn aplikacje(&self, procesy: &[i32]) -> Retained<NSArray<SCRunningApplication>> {
        let wybrane: Vec<Retained<SCRunningApplication>> =
            unsafe { self.0.applications() }.iter().filter(|a| procesy.contains(&unsafe { a.processID() })).collect();
        NSArray::from_retained_slice(&wybrane)
    }
}

/// Filtr: cały ekran bez podanych aplikacji (np. bez samego Clipeona).
pub fn filtr_bez(ekran: &SCDisplay, aplikacje: &NSArray<SCRunningApplication>) -> Retained<SCContentFilter> {
    unsafe {
        SCContentFilter::initWithDisplay_excludingApplications_exceptingWindows(
            SCContentFilter::alloc(),
            ekran,
            aplikacje,
            &NSArray::new(),
        )
    }
}

/// Filtr: tylko podane aplikacje (np. sama gra — do dźwięku gry).
pub fn filtr_tylko(ekran: &SCDisplay, aplikacje: &NSArray<SCRunningApplication>) -> Retained<SCContentFilter> {
    unsafe {
        SCContentFilter::initWithDisplay_includingApplications_exceptingWindows(
            SCContentFilter::alloc(),
            ekran,
            aplikacje,
            &NSArray::new(),
        )
    }
}

/// Działający strumień ScreenCaptureKit; zniszczenie go zatrzymuje przechwytywanie.
pub struct Strumien {
    strumien: Retained<SCStream>,
    _wyjscie: Retained<Wyjscie>,
    _kolejka: DispatchRetained<DispatchQueue>,
    zatrzymany: bool,
}

// SCStream można zatrzymać z dowolnego wątku; wyjście trzyma tylko odbiorców Send + Sync
unsafe impl Send for Strumien {}

impl Strumien {
    /// Startuje strumień. `obraz`/`dzwiek` dostają próbki, `koniec` — opis błędu, gdy system przerwie
    /// przechwytywanie (np. odebrana zgoda, odłączony ekran).
    pub fn uruchom(
        nazwa: &str,
        filtr: &SCContentFilter,
        konfiguracja: &SCStreamConfiguration,
        obraz: Option<Odbiorca>,
        dzwiek: Option<Odbiorca>,
        koniec: impl Fn(String) + Send + Sync + 'static,
    ) -> Result<Strumien, String> {
        let z_dzwiekiem = dzwiek.is_some();
        let wyjscie = Wyjscie::nowe(Ivars { obraz, dzwiek, koniec: Box::new(koniec) });
        let kolejka = DispatchQueue::new(&format!("pl.clipeon.{nazwa}"), None);
        let strumien = unsafe {
            SCStream::initWithFilter_configuration_delegate(
                SCStream::alloc(),
                filtr,
                konfiguracja,
                Some(ProtocolObject::from_ref(&*wyjscie)),
            )
        };
        let wyjscie_ref: &ProtocolObject<dyn SCStreamOutput> = ProtocolObject::from_ref(&*wyjscie);
        // Obraz odbieramy zawsze (bez odbiorcy ekranu macOS zapycha dziennik „stream output NOT found”)
        unsafe {
            strumien
                .addStreamOutput_type_sampleHandlerQueue_error(wyjscie_ref, SCStreamOutputType::Screen, Some(&kolejka))
                .map_err(|e| opis_bledu(&e))?;
            if z_dzwiekiem {
                strumien
                    .addStreamOutput_type_sampleHandlerQueue_error(wyjscie_ref, SCStreamOutputType::Audio, Some(&kolejka))
                    .map_err(|e| opis_bledu(&e))?;
            }
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let blok = RcBlock::new(move |e: *mut NSError| {
            let _ = tx.try_send(if e.is_null() { Ok(()) } else { Err(opis_wskaznika(e)) });
        });
        unsafe { strumien.startCaptureWithCompletionHandler(Some(&blok)) };
        czekaj(rx, "start nagrywania ekranu")?;
        Ok(Strumien { strumien, _wyjscie: wyjscie, _kolejka: kolejka, zatrzymany: false })
    }

    /// Zatrzymuje przechwytywanie i czeka (najwyżej kilka sekund), aż system je zamknie.
    pub fn zatrzymaj(mut self) -> Result<(), String> {
        self.zatrzymaj_i_czekaj()
    }

    fn zatrzymaj_i_czekaj(&mut self) -> Result<(), String> {
        if std::mem::replace(&mut self.zatrzymany, true) {
            return Ok(());
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let blok = RcBlock::new(move |e: *mut NSError| {
            let _ = tx.try_send(if e.is_null() { Ok(()) } else { Err(opis_wskaznika(e)) });
        });
        unsafe { self.strumien.stopCaptureWithCompletionHandler(Some(&blok)) };
        czekaj(rx, "koniec nagrywania ekranu")
    }
}

impl Drop for Strumien {
    fn drop(&mut self) {
        let _ = self.zatrzymaj_i_czekaj();
    }
}

/// Konfiguracja strumienia: obraz w×h BGRA, najwyżej `fps` klatek na sekundę (0 = sam dźwięk).
pub fn konfiguracja(w: u32, h: u32, fps: u32, kursor: bool, dzwiek: bool) -> Retained<SCStreamConfiguration> {
    use objc2_core_media::CMTime;
    let k = unsafe { SCStreamConfiguration::new() };
    unsafe {
        k.setWidth(w as usize);
        k.setHeight(h as usize);
        k.setPixelFormat(objc2_core_video::kCVPixelFormatType_32BGRA);
        k.setShowsCursor(kursor);
        // Klatki co pół okresu nagrania (jak na Windows: spóźniona klatka nie zamienia się w powtórkę)
        k.setMinimumFrameInterval(if fps == 0 { CMTime::new(1, 1) } else { CMTime::new(1, (fps * 2) as i32) });
        k.setQueueDepth(if fps == 0 { 3 } else { 5 });
        if dzwiek {
            k.setCapturesAudio(true);
            k.setSampleRate(48_000);
            k.setChannelCount(2);
            k.setExcludesCurrentProcessAudio(true);
        }
    }
    k
}

/// Czy macOS już pozwolił nagrywać ekran (bez pytania użytkownika).
pub fn jest_zgoda() -> bool {
    objc2_core_graphics::CGPreflightScreenCaptureAccess()
}

/// Pokazuje systemową prośbę o zgodę na nagrywanie ekranu (tylko za pierwszym razem; potem macOS
/// odsyła do Ustawień systemowych).
pub fn popros_o_zgode() -> bool {
    objc2_core_graphics::CGRequestScreenCaptureAccess()
}
