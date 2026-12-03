// macOS: rozpoznawanie gry na wierzchu przez NSWorkspace (aplikacja na pierwszym planie, jej nazwa,
// proces i ikona). Typy i zasady takie same jak w gra.rs dla Windows: grą jest każdy program z oknem
// poza listą programów, które na pewno grą nie są (przeglądarki, komunikatory, muzyka, launchery).
use objc2::rc::Retained;
use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};

/// Program, który Clipeon uznaje za grę.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Gra {
    /// Ładna nazwa, np. „Minecraft”
    pub nazwa: String,
    /// Nazwa pliku programu z paczki .app (po niej zapamiętujemy wybór)
    pub proces: String,
    /// Ścieżka paczki .app (z niej bierzemy ikonę); pusta, gdy nie wiadomo
    #[serde(skip)]
    pub sciezka: String,
}

/// Programy, które nigdy nie są grą (nazwy plików programów, małymi literami). Bez wybranej gry ścieżka
/// „Gra” bierze dźwięk ostatniego programu na wierzchu — Discord nie może tam trafić.
const POMIJANE: &[&str] = &[
    // System
    "finder",
    "dock",
    "systemuiserver",
    "loginwindow",
    "controlcenter",
    "notificationcenter",
    "spotlight",
    "system settings",
    "system preferences",
    "activity monitor",
    "terminal",
    "iterm2",
    "textedit",
    "preview",
    "screencaptureui",
    "screenshot",
    // Przeglądarki
    "safari",
    "google chrome",
    "firefox",
    "microsoft edge",
    "opera",
    "brave browser",
    "arc",
    "vivaldi",
    "orion",
    "zen",
    // Komunikatory
    "discord",
    "discord ptb",
    "discord canary",
    "slack",
    "teams",
    "microsoft teams",
    "msteams",
    "telegram",
    "whatsapp",
    "signal",
    "zoom.us",
    "skype",
    "messages",
    "facetime",
    "mail",
    "teamspeak",
    "teamspeak 3 client",
    "ts3client_mac",
    "mumble",
    "element",
    "guilded",
    // Muzyka i filmy
    "spotify",
    "music",
    "tv",
    "podcasts",
    "quicktime player",
    "vlc",
    "iina",
    // Launchery i sklepy z grami
    "steam_osx",
    "steam",
    "steam helper",
    "epic games launcher",
    "battle.net",
    "eadesktop",
    "ea",
    "gog galaxy",
    "app store",
    "crossover",
    // Nagrywanie i narzędzia
    "obs",
    "medal",
    "xcode",
    "electron",
    "code",
    "visual studio code",
    "notes",
    "calendar",
    "reminders",
    "photos",
    "clipeon",
    "clipper",
    // Asystenci AI i notatki
    "claude",
    "chatgpt",
    "obsidian",
];

/// Czy ten program może być grą (nazwa pliku programu, bez względu na wielkość liter).
pub fn mozliwa_gra(proces: &str) -> bool {
    let p = proces.to_lowercase();
    let p = p.trim_end_matches(".app");
    !p.is_empty() && !POMIJANE.contains(&p)
}

/// Czy dwie nazwy programów to ten sam program.
pub fn ten_sam(a: &str, b: &str) -> bool {
    a.trim_end_matches(".app").eq_ignore_ascii_case(b.trim_end_matches(".app"))
}

/// Program z działającej aplikacji. None dla samego Clipeona i aplikacji bez okien (w tle).
fn z_aplikacji(a: &NSRunningApplication) -> Option<Gra> {
    if a.processIdentifier() as u32 == std::process::id() || a.activationPolicy() != NSApplicationActivationPolicy::Regular {
        return None;
    }
    let proces = a
        .executableURL()
        .and_then(|u| u.lastPathComponent())
        .map(|n| n.to_string())
        .filter(|n| !n.is_empty())
        .or_else(|| a.localizedName().map(|n| n.to_string()))?;
    let nazwa = a.localizedName().map(|n| n.to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| proces.clone());
    let sciezka = a.bundleURL().and_then(|u| u.path()).map(|p| p.to_string()).unwrap_or_default();
    Some(Gra { nazwa, proces, sciezka })
}

fn aplikacje() -> Vec<Retained<NSRunningApplication>> {
    NSWorkspace::sharedWorkspace().runningApplications().to_vec()
}

/// Program na pierwszym planie (też przeglądarka czy Discord — do nazwy klipu z pulpitu). None, gdy
/// na wierzchu jest Finder (pulpit) albo sam Clipeon. Mac ma jedną aplikację na pierwszym planie dla
/// wszystkich ekranów, więc monitor nie ma tu znaczenia.
pub fn na_wierzchu(_monitor: &str) -> Option<Gra> {
    let a = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    z_aplikacji(&a).filter(|g| !ten_sam(&g.proces, "Finder"))
}

/// Pilnuje, czy na wierzchu jest gra (ustawienie „Nagrywaj tylko grę”). Wołane przy każdej klatce,
/// więc sprawdza najwyżej dwa razy na sekundę.
pub struct TylkoGra {
    wybrana: String,
    sprawdzone: Option<std::time::Instant>,
    gra: bool,
}

impl TylkoGra {
    pub fn nowe(_monitor: &str, wybrana: &str) -> Self {
        TylkoGra { wybrana: wybrana.to_string(), sprawdzone: None, gra: true }
    }

    /// Czy obraz z ekranu można teraz nagrywać: na wierzchu jest gra (wybrana albo dowolna).
    pub fn mozna_nagrywac(&mut self) -> bool {
        if self.sprawdzone.is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(500)) {
            return self.gra;
        }
        self.sprawdzone = Some(std::time::Instant::now());
        self.gra = na_wierzchu("")
            .is_some_and(|g| mozliwa_gra(&g.proces) && (self.wybrana.is_empty() || ten_sam(&g.proces, &self.wybrana)));
        self.gra
    }
}

/// Numer procesu programu (dla nagrywania dźwięku samej gry).
pub fn pid(proces: &str) -> Option<u32> {
    aplikacje()
        .iter()
        .filter(|a| !a.isTerminated())
        .find(|a| z_aplikacji(a).is_some_and(|g| ten_sam(&g.proces, proces)))
        .map(|a| a.processIdentifier() as u32)
}

/// Czy wybrany program jest uruchomiony.
pub fn dziala(proces: &str) -> bool {
    pid(proces).is_some()
}

/// Działające programy: (ścieżka paczki .app, nazwa) — do szukania ikony gry po nazwie z klipu.
pub fn dzialajace_programy() -> Vec<(String, Option<String>)> {
    aplikacje().iter().filter_map(|a| z_aplikacji(a)).filter(|g| !g.sciezka.is_empty()).map(|g| (g.sciezka, Some(g.nazwa))).collect()
}

/// Programy do wyboru w ustawieniach: aplikacje z oknami, które mogą być grą.
pub fn lista() -> Vec<Gra> {
    let mut l: Vec<Gra> = Vec::new();
    for g in aplikacje().iter().filter_map(|a| z_aplikacji(a)) {
        if mozliwa_gra(&g.proces) && !l.iter().any(|x| ten_sam(&x.proces, &g.proces)) {
            l.push(g);
        }
    }
    l.sort_by_key(|g| g.nazwa.to_lowercase());
    l
}

/// Ikona programu (paczki .app albo dowolnego pliku) jako PNG rozmiar×rozmiar.
pub fn ikona_png(sciezka: &str, rozmiar: u32) -> Option<Vec<u8>> {
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo};
    if sciezka.is_empty() || !std::path::Path::new(sciezka).exists() {
        return None;
    }
    let obraz = NSWorkspace::sharedWorkspace().iconForFile(&objc2_foundation::NSString::from_str(sciezka));
    let r = rozmiar as f64;
    let mut prostokat = CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: r, height: r } };
    let cg = unsafe { obraz.CGImageForProposedRect_context_hints(&mut prostokat, None, None) }?;
    let n = rozmiar as usize;
    let mut piksele = vec![0u8; n * n * 4];
    let przestrzen = CGColorSpace::new_device_rgb()?;
    let kontekst = unsafe {
        CGBitmapContextCreate(piksele.as_mut_ptr().cast(), n, n, 8, n * 4, Some(&przestrzen), CGImageAlphaInfo::PremultipliedLast.0)
    }?;
    CGContext::draw_image(Some(&kontekst), CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: r, height: r } }, Some(&cg));
    drop(kontekst);
    // Alfa przemnożona → zwykła (PNG)
    for p in piksele.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 && a < 255 {
            for k in &mut p[..3] {
                *k = ((*k as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    if piksele.chunks_exact(4).all(|p| p[3] == 0) {
        return None;
    }
    Some(crate::png::zakoduj(&piksele, rozmiar, rozmiar))
}

/// Na Macu ikona jest w paczce .app (bez numerów ikon w pliku jak w .exe).
pub fn ikona_png_z(sciezka: &str, _indeks: i32, rozmiar: u32) -> Option<Vec<u8>> {
    ikona_png(sciezka, rozmiar)
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn programy_ktore_nie_sa_gra() {
        assert!(!mozliwa_gra("Discord"));
        assert!(!mozliwa_gra("Google Chrome"));
        assert!(!mozliwa_gra("Safari.app"));
        assert!(mozliwa_gra("Minecraft"));
        assert!(mozliwa_gra("java"));
        assert!(ten_sam("Minecraft.app", "minecraft"));
    }
}
