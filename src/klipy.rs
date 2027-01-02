// Biblioteka klipów: lista plików MP4 z folderu klipów, miniatury (z pamięcią podręczną), usuwanie.
use crate::Zablokuj;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Serialize)]
pub struct Klip {
    pub sciezka: PathBuf,
    pub nazwa: String,
    pub rozmiar: u64,
    /// Czas modyfikacji w ms od 1970 (do sortowania i wyświetlania daty)
    pub czas_ms: u64,
    /// Klip nagrany w trybie pulpitu (nazwa zaczyna się od „Clipeon_Pulpit_”)
    pub pulpit: bool,
    /// Długie nagranie (nazwa zaczyna się od „Clipeon_Film_”) — biblioteka pokazuje je w zakładce Filmy
    pub film: bool,
    /// Gra albo program z metadanych klipu, jeśli biblioteka już ją zna (z pamięci miniatur);
    /// pusta, gdy klipu jeszcze nie oglądała albo klip nie ma nazwy gry
    pub gra: String,
    /// Gwiazdka w bibliotece (`ulubione.rs`)
    pub ulubiony: bool,
    /// Nazwa nadana przez użytkownika („Zmień nazwę”); pusta, gdy plik ma nazwę z datą od Clipeona
    pub wlasna: String,
}

#[derive(Serialize)]
pub struct Miniatura {
    pub obraz: PathBuf,
    /// Długość klipu w sekundach (0, jeśli nie udało się odczytać)
    pub dlugosc: f64,
    /// Nazwa gry zapisana w metadanych klipu (pusta, gdy klip jej nie ma)
    pub gra: String,
}

/// Klipy z folderu i z podfolderów miesięcy (2026-11), od najnowszego.
/// Klipy z wersji do 1.3.1 leżą prosto w folderze — dlatego czytamy oba poziomy.
pub fn lista(folder: &Path) -> Vec<Klip> {
    let mut klipy = Vec::new();
    zbierz(folder, &mut klipy);
    let Ok(wpisy) = std::fs::read_dir(folder) else { return klipy };
    for w in wpisy.flatten() {
        if w.file_type().is_ok_and(|t| t.is_dir()) {
            zbierz(&w.path(), &mut klipy);
        }
    }
    klipy.sort_by_key(|k| std::cmp::Reverse(k.czas_ms));
    let ulubione = crate::ulubione::wszystkie();
    for k in &mut klipy {
        k.ulubiony = ulubione.contains(&k.nazwa);
    }
    klipy
}

/// Dokłada klipy z jednego folderu (bez wchodzenia głębiej).
fn zbierz(folder: &Path, klipy: &mut Vec<Klip>) {
    let Ok(wpisy) = std::fs::read_dir(folder) else { return };
    let miniatury = folder_miniatur();
    for w in wpisy.flatten() {
        if !w.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) {
            continue;
        }
        let Ok(m) = w.metadata() else { continue };
        let Some(czas_ms) = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64)
        else {
            continue;
        };
        let nazwa = w.file_name().to_string_lossy().into_owned();
        let pulpit = nazwa.starts_with("Clipeon_Pulpit_");
        let film = jest_filmem(&nazwa);
        // Ten sam klucz co w miniatura(): nazwa pliku bez rozszerzenia + rozmiar
        let stem = w.path().file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let gra = std::fs::read_to_string(miniatury.join(format!("{stem}-{}.gra.txt", m.len())))
            .unwrap_or_default()
            .trim()
            .to_string();
        let wlasna = wlasna_nazwa(&stem).to_string();
        klipy.push(Klip { sciezka: w.path(), nazwa, rozmiar: m.len(), czas_ms, pulpit, film, gra, ulubiony: false, wlasna });
    }
}

/// Przedrostki nazw plików Clipeona. Film i pulpit zostają też po zmianie nazwy (od nich zależy
/// zakładka Filmy i grupa „Pulpit”).
const PRZEDROSTEK_FILMU: &str = "Clipeon_Film_";
const PRZEDROSTEK_PULPITU: &str = "Clipeon_Pulpit_";

/// Nazwa nadana przez użytkownika: nazwa pliku bez przedrostka Clipeona, o ile nie zaczyna się od daty
/// („Clipeon_2026-12-26_18-30-00” = nazwa od Clipeona, także z dopiskami edytora „_cut”, „_2”).
fn wlasna_nazwa(stem: &str) -> &str {
    let reszta = [PRZEDROSTEK_FILMU, PRZEDROSTEK_PULPITU, "Clipeon_"]
        .iter()
        .find_map(|p| stem.strip_prefix(p))
        .unwrap_or(stem);
    let b = reszta.as_bytes();
    let data = b.len() >= 10 && b[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
    if data && reszta.len() != stem.len() { "" } else { reszta }
}

/// Nazwa od użytkownika przerobiona na bezpieczną nazwę pliku Windows.
fn czysta_nazwa_pliku(tekst: &str) -> Result<String, String> {
    let nazwa: String = tekst
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .take(80)
        .collect();
    let nazwa = nazwa.trim().trim_end_matches(['.', ' ']).to_string();
    if nazwa.is_empty() {
        return Err("Pusta nazwa".into());
    }
    let rdzen = nazwa.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let zarezerwowana = ["CON", "PRN", "AUX", "NUL"].contains(&rdzen.as_str())
        || ((rdzen.starts_with("COM") || rdzen.starts_with("LPT")) && rdzen.len() == 4 && rdzen.as_bytes()[3].is_ascii_digit());
    if zarezerwowana {
        return Err("Zła nazwa".into());
    }
    Ok(nazwa)
}

/// Zmienia nazwę klipu (w tym samym folderze). Miniatura i gwiazdka idą za klipem. Zwraca nową ścieżkę.
pub fn zmien_nazwe(klip: &Path, nowa: &str) -> Result<PathBuf, String> {
    if w_uzyciu(klip) {
        return Err("Ten klip jest właśnie zapisywany w nowej wersji — spróbuj za chwilę".into());
    }
    let stara = klip.file_name().ok_or("To nie jest plik klipu")?.to_string_lossy().into_owned();
    let przedrostek = if jest_filmem(&stara) {
        PRZEDROSTEK_FILMU
    } else if stara.starts_with(PRZEDROSTEK_PULPITU) {
        PRZEDROSTEK_PULPITU
    } else {
        ""
    };
    let nazwa = format!("{przedrostek}{}.mp4", czysta_nazwa_pliku(nowa)?);
    let cel = klip.with_file_name(&nazwa);
    if nazwa == stara {
        return Ok(cel);
    }
    // Sama zmiana wielkości liter: na Windows to ten sam plik
    if cel.exists() && !nazwa.eq_ignore_ascii_case(&stara) {
        return Err("Taka nazwa już jest".into());
    }
    let stary_klucz = klucz(klip).ok();
    std::fs::rename(klip, &cel).map_err(|e| format!("Nie udało się zmienić nazwy: {e}"))?;
    if let (Some(k), Ok(nowy)) = (stary_klucz, klucz(&cel)) {
        let folder = folder_miniatur();
        for koncowka in [".jpg", ".txt", ".gra.txt", ".maly.png", ".szary.png"] {
            let _ = std::fs::rename(folder.join(format!("{k}{koncowka}")), folder.join(format!("{nowy}{koncowka}")));
        }
    }
    if let Err(e) = crate::ulubione::przenies(&stara, &nazwa) {
        crate::dziennik::blad(&e);
    }
    Ok(cel)
}

/// Czy plik o tej nazwie to film (długie nagranie albo jego przycięta / skompresowana kopia).
pub fn jest_filmem(nazwa: &str) -> bool {
    nazwa.strip_prefix(crate::film::PRZEDROSTEK).is_some_and(|r| r.starts_with('_'))
}

/// Folder pamięci podręcznej miniatur: %LOCALAPPDATA%\pl.clipper.app\miniatury (folder danych
/// aplikacji — instalator może go wyczyścić przy odinstalowaniu; %LOCALAPPDATA%\Clipeon to folder programu).
pub fn folder_miniatur() -> PathBuf {
    let baza = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    baza.join("pl.clipper.app").join("miniatury")
}

/// Ikona programu o tej nazwie (tej samej, co w metadanych klipu), jeśli Clipeon ją zapisał.
pub fn ikona_programu(nazwa: &str) -> Option<PathBuf> {
    let plik = plik_ikony(nazwa)?;
    std::fs::metadata(&plik).is_ok_and(|m| m.len() > 0).then_some(plik)
}

/// Zapisuje ikonę programu z jego pliku .exe (raz — kolejne wywołania nic nie robią). Biblioteka
/// pokazuje ją przy klipach tej gry; klip ma w metadanych tylko nazwę, więc ikony leżą pod nazwą.
pub fn zapamietaj_ikone(program: &crate::gra::Gra) {
    let Some(plik) = plik_ikony(&program.nazwa) else { return };
    if program.sciezka.is_empty() || plik.exists() {
        return;
    }
    let Some(png) = crate::gra::ikona_png(&program.sciezka, 48) else { return };
    if std::fs::create_dir_all(plik.parent().unwrap_or(Path::new("."))).is_ok() {
        let _ = std::fs::write(&plik, png);
    }
}

/// Szuka ikony programu po samej nazwie (klip z czasów, gdy Clipeon nie zapisywał ikon) i zapisuje ją
/// jak `zapamietaj_ikone`. Każdą nazwę szukamy najwyżej raz na uruchomienie programu.
pub fn poszukaj_ikony(nazwa: &str) -> Option<PathBuf> {
    use crate::Zablokuj;
    static SZUKANE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let plik = plik_ikony(nazwa)?;
    {
        let mut szukane = SZUKANE.zablokuj();
        if szukane.iter().any(|n| n == nazwa) {
            return None;
        }
        szukane.push(nazwa.to_string());
    }
    let zrodlo = crate::ikony_gier::znajdz(nazwa)?;
    let png = crate::gra::ikona_png_z(&zrodlo.plik, zrodlo.indeks, 48)?;
    std::fs::create_dir_all(plik.parent()?).ok()?;
    std::fs::write(&plik, png).ok()?;
    crate::dziennik::info(&format!("Ikona „{nazwa}” znaleziona: {}", zrodlo.plik));
    Some(plik)
}

/// Plik ikony programu: miniatury\ikony\<nazwa>.png (znaki niedozwolone w nazwie pliku zamienione na _).
fn plik_ikony(nazwa: &str) -> Option<PathBuf> {
    let nazwa = crate::ffmpeg::czysta_nazwa(nazwa);
    if nazwa.is_empty() {
        return None;
    }
    let bezpieczna: String = nazwa
        .chars()
        .take(80)
        .map(|z| if z.is_alphanumeric() || " -_.()+&'".contains(z) { z } else { '_' })
        .collect();
    let bezpieczna = bezpieczna.trim_end_matches(['.', ' ']);
    if bezpieczna.is_empty() {
        return None;
    }
    Some(folder_miniatur().join("ikony").join(format!("{bezpieczna}.png")))
}

/// Folder plików przygotowanych do przeciągnięcia z edytora (np. przycięty klip wrzucany na Discorda):
/// %LOCALAPPDATA%\pl.clipper.app\przeciaganie. Leżą poza folderem klipów, więc nie trafiają do
/// biblioteki — na stałe zapisuje tylko przycisk „Zapisz” w edytorze.
pub fn folder_przeciagania() -> PathBuf {
    let baza = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    baza.join("pl.clipper.app").join("przeciaganie")
}

/// Tyle leży plik przygotowany do przeciągnięcia. Od razu po upuszczeniu usunąć go nie można:
/// Discord czyta plik dopiero przy wysyłaniu wiadomości.
pub const PRZECIAGANE_ZOSTAJA: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

/// Usuwa stare pliki przygotowane do przeciągnięcia (przy starcie i potem co godzinę).
pub fn sprzataj_przeciagane() {
    let ile = usun_starsze(&folder_przeciagania(), PRZECIAGANE_ZOSTAJA);
    if ile > 0 {
        crate::dziennik::info(&format!("Usunięto stare pliki przygotowane do przeciągnięcia: {ile}"));
    }
}

/// Usuwa z folderu (bez podfolderów) pliki starsze niż `wiek`. Zwraca, ile usunął.
fn usun_starsze(folder: &Path, wiek: std::time::Duration) -> usize {
    let Ok(wpisy) = std::fs::read_dir(folder) else { return 0 };
    let teraz = std::time::SystemTime::now();
    wpisy
        .flatten()
        .filter(|w| {
            w.metadata().is_ok_and(|m| {
                m.is_file() && m.modified().is_ok_and(|t| teraz.duration_since(t).is_ok_and(|d| d > wiek))
            })
        })
        .filter(|w| std::fs::remove_file(w.path()).is_ok())
        .count()
}

/// Usuwa starą pamięć podręczną miniatur z wersji sprzed 1.0 (same miniatury, odtworzą się same).
pub fn usun_stara_pamiec_podreczna() {
    if let Some(baza) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        let stara = baza.join("Clipper").join("miniatury");
        if stara.is_dir() {
            // Plik po pliku: remove_dir_all bywa odrzucany przez system (os error 4395) w AppData
            if let Ok(wpisy) = std::fs::read_dir(&stara) {
                for w in wpisy.flatten() {
                    let _ = std::fs::remove_file(w.path());
                }
            }
            match std::fs::remove_dir(&stara) {
                Ok(()) => crate::dziennik::info("Usunięto starą pamięć podręczną miniatur"),
                Err(e) => crate::dziennik::blad(&format!("Nie udało się usunąć starej pamięci miniatur: {e}")),
            }
        }
    }
}

/// Klucz pamięci podręcznej: nazwa pliku + rozmiar (nowy plik o tej samej nazwie dostaje nową miniaturę).
fn klucz(klip: &Path) -> Result<String, String> {
    let rozmiar = std::fs::metadata(klip).map_err(|e| e.to_string())?.len();
    Ok(format!("{}-{rozmiar}", klip.file_stem().unwrap_or_default().to_string_lossy()))
}

/// Miniatura JPG i długość klipu; generowane raz przez ffmpeg, potem brane z dysku.
pub fn miniatura(klip: &Path) -> Result<Miniatura, String> {
    let folder = folder_miniatur();
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let k = klucz(klip)?;
    let (obraz, plik_dlugosci) = (folder.join(format!("{k}.jpg")), folder.join(format!("{k}.txt")));
    let plik_gry = folder.join(format!("{k}.gra.txt"));

    // Pusty plik (np. po przerwanym generowaniu) traktujemy jak brak miniatury
    if std::fs::metadata(&obraz).is_ok_and(|m| m.len() > 0) {
        let dlugosc = std::fs::read_to_string(&plik_dlugosci).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0.0);
        let gra = std::fs::read_to_string(&plik_gry).unwrap_or_default().trim().to_string();
        return Ok(Miniatura { obraz, dlugosc, gra });
    }

    let wynik = crate::ffmpeg::komenda()
        .args(["-hide_banner", "-y", "-ss", "0.5", "-i"])
        .arg(klip)
        .args(["-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "4"])
        .arg(&obraz)
        .output()
        .map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
    if !std::fs::metadata(&obraz).is_ok_and(|m| m.len() > 0) {
        let _ = std::fs::remove_file(&obraz);
        return Err("Nie udało się wygenerować miniatury".into());
    }
    let opis = String::from_utf8_lossy(&wynik.stderr);
    let dlugosc = dlugosc_z_opisu(&opis).unwrap_or(0.0);
    let gra = nazwa_gry_z_opisu(&opis).unwrap_or_default();
    let _ = std::fs::write(&plik_dlugosci, dlugosc.to_string());
    let _ = std::fs::write(&plik_gry, &gra);
    Ok(Miniatura { obraz, dlugosc, gra })
}

/// Kadr do dymka po zapisie: obrazek `szer`×`wys` (0x00RRGGBB, przycięty do tych proporcji) i długość
/// klipu w sekundach. Najpierw ostatnia klatka kluczowa (są co sekundę, a
/// końcówka klipu to chwila, dla której go zapisano; jedna klatka kluczowa dekoduje się od ręki), a gdy
/// jej nie ma (np. plik z innym odstępem klatek kluczowych) — pierwsza klatka pliku. Zwykły priorytet
/// (to ułamek sekundy pracy, a z niskim gra potrafiła go dusić przez sekundy) i najwyżej `limit`:
/// na wolnym albo zajętym komputerze dymek nie może czekać w nieskończoność — wtedy jest bez kadru.
pub fn kadr_dymka(klip: &Path, szer: i32, wys: i32, limit: std::time::Duration) -> Option<(Vec<u32>, f64)> {
    let koniec = std::time::Instant::now() + limit;
    let filtr = format!("scale={szer}:{wys}:force_original_aspect_ratio=increase:flags=bilinear,crop={szer}:{wys},format=bgra");
    for poczatek in [&["-skip_frame", "nokey", "-sseof", "-2"][..], &["-ss", "0"][..]] {
        let mut cmd = crate::ffmpeg::komenda_pilna();
        cmd.args(["-hide_banner", "-nostdin"])
            .args(poczatek)
            .arg("-i")
            .arg(klip)
            .args(["-map", "0:v:0", "-frames:v", "1", "-an", "-sn", "-dn", "-vf", &filtr, "-f", "rawvideo", "-"]);
        let (bajty, opis) = uruchom_z_limitem(cmd, koniec)?;
        if let Some(piksele) = piksele_kadru(&bajty, szer, wys) {
            return Some((piksele, dlugosc_z_opisu(&opis).unwrap_or(0.0)));
        }
    }
    None
}

/// Uruchamia ffmpeg i zwraca (stdout, stderr), albo `None`, gdy się nie uruchomił albo nie skończył
/// do `koniec` (wtedy jest zabijany). Oba potoki czytamy w tle, żeby ffmpeg nie stanął na pełnym.
fn uruchom_z_limitem(mut cmd: std::process::Command, koniec: std::time::Instant) -> Option<(Vec<u8>, String)> {
    use std::io::Read;
    use std::process::Stdio;
    let mut proces = crate::ffmpeg::uruchom_pilnie(cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())).ok()?;
    let (mut wyjscie, mut bledy) = (proces.stdout.take()?, proces.stderr.take()?);
    let czytaj_wyjscie = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = wyjscie.read_to_end(&mut b);
        b
    });
    let czytaj_bledy = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = bledy.read_to_end(&mut s);
        String::from_utf8_lossy(&s).into_owned()
    });
    loop {
        match proces.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < koniec => std::thread::sleep(std::time::Duration::from_millis(10)),
            _ => {
                let _ = proces.kill();
                let _ = proces.wait();
                crate::dziennik::info("Kadr do dymka: ffmpeg nie zdążył, dymek bez kadru");
                return None;
            }
        }
    }
    Some((czytaj_wyjscie.join().ok()?, czytaj_bledy.join().unwrap_or_default()))
}

/// Surowa klatka BGRA z ffmpeg → piksele 0x00RRGGBB; `None`, gdy klatka ma inny rozmiar, niż zamówiono.
fn piksele_kadru(bajty: &[u8], szer: i32, wys: i32) -> Option<Vec<u32>> {
    if szer <= 0 || wys <= 0 || bajty.len() != (szer * wys * 4) as usize {
        return None;
    }
    Some(crate::rysunek_dymka::piksele(bajty))
}

/// Nazwa gry z metadanych klipu: pole `title` opisane przed linią „Duration:”.
/// Dalsze pola `title` należą już do ścieżek dźwięku („Gra + mikrofon”), więc ich nie bierzemy.
fn nazwa_gry_z_opisu(opis: &str) -> Option<String> {
    for linia in opis.lines() {
        let l = linia.trim();
        if l.starts_with("Duration:") {
            return None;
        }
        if let Some((klucz, wartosc)) = l.split_once(':')
            && klucz.trim() == "title"
            && !crate::ffmpeg::czysta_nazwa(wartosc).is_empty()
        {
            return Some(crate::ffmpeg::czysta_nazwa(wartosc));
        }
    }
    None
}

/// Sprawdza, że ścieżka z okna to plik MP4 w folderze klipów albo w jego podfolderze miesiąca
/// (okno nie może wskazać dowolnego pliku; głębiej niż jeden poziom nie wpuszczamy).
pub fn sprawdz_sciezke(folder: &Path, klip: &Path) -> Result<PathBuf, String> {
    sprawdz(folder, klip, &["mp4"])
}

/// Jak `sprawdz_sciezke`, ale przepuszcza też GIF i WebP zapisane z edytora oraz pliki przygotowane
/// do przeciągnięcia (folder `folder_przeciagania`) — do przeciągania i „Pokaż w folderze”.
pub fn sprawdz_wynik(folder: &Path, plik: &Path) -> Result<PathBuf, String> {
    sprawdz_wynik_w(folder, &folder_przeciagania(), plik)
}

fn sprawdz_wynik_w(folder: &Path, przeciaganie: &Path, plik: &Path) -> Result<PathBuf, String> {
    const ROZSZERZENIA: &[&str] = &["mp4", "gif", "webp"];
    sprawdz(folder, plik, ROZSZERZENIA).or_else(|blad| sprawdz_w(przeciaganie, plik, ROZSZERZENIA, false).map_err(|_| blad))
}

fn sprawdz(folder: &Path, klip: &Path, rozszerzenia: &[&str]) -> Result<PathBuf, String> {
    sprawdz_w(folder, klip, rozszerzenia, true)
}

/// `podfoldery` = wpuszczamy też jeden poziom niżej (podfoldery miesięcy w folderze klipów).
fn sprawdz_w(folder: &Path, klip: &Path, rozszerzenia: &[&str], podfoldery: bool) -> Result<PathBuf, String> {
    let klip = klip.canonicalize().map_err(|_| "Klip nie istnieje".to_string())?;
    let folder = folder.canonicalize().map_err(|_| "Folder klipów nie istnieje".to_string())?;
    let mp4 = klip.extension().is_some_and(|e| rozszerzenia.iter().any(|r| e.eq_ignore_ascii_case(r)));
    let rodzic = klip.parent();
    let w_folderze = rodzic == Some(folder.as_path())
        || (podfoldery && rodzic.and_then(|r| r.parent()) == Some(folder.as_path()));
    if !mp4 || !w_folderze {
        return Err("Ten plik nie jest klipem z folderu klipów".into());
    }
    // canonicalize daje ścieżkę z przedrostkiem \\?\, którego Eksplorator nie rozumie
    let tekst = klip.to_string_lossy();
    Ok(PathBuf::from(tekst.strip_prefix(r"\\?\").unwrap_or(&tekst)))
}

/// Pliki, na których trwa właśnie eksport (źródło); znormalizowane do małych liter.
static W_UZYCIU: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn klucz_uzycia(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

/// Oznacza plik jako używany do końca życia zwróconej blokady.
pub struct Uzywany(String);

impl Drop for Uzywany {
    fn drop(&mut self) {
        let mut l = W_UZYCIU.zablokuj();
        if let Some(i) = l.iter().position(|x| *x == self.0) {
            l.remove(i);
        }
    }
}

pub fn uzywaj(p: &Path) -> Uzywany {
    let k = klucz_uzycia(p);
    W_UZYCIU.zablokuj().push(k.clone());
    Uzywany(k)
}

pub fn w_uzyciu(p: &Path) -> bool {
    W_UZYCIU.zablokuj().contains(&klucz_uzycia(p))
}

/// Przenosi klip do Kosza (da się go przywrócić) i usuwa jego miniaturę oraz gwiazdkę.
pub fn usun(klip: &Path) -> Result<(), String> {
    if w_uzyciu(klip) {
        return Err("Ten klip jest właśnie zapisywany w nowej wersji — spróbuj za chwilę".into());
    }
    if let Ok(k) = klucz(klip) {
        let folder = folder_miniatur();
        let _ = std::fs::remove_file(folder.join(format!("{k}.jpg")));
        let _ = std::fs::remove_file(folder.join(format!("{k}.txt")));
        let _ = std::fs::remove_file(folder.join(format!("{k}.gra.txt")));
        let _ = std::fs::remove_file(folder.join(format!("{k}.maly.png")));
        let _ = std::fs::remove_file(folder.join(format!("{k}.duch.png"))); // sprzed 1.5.8
        let _ = std::fs::remove_file(folder.join(format!("{k}.szary.png")));
    }
    trash::delete(klip).map_err(|e| format!("Nie udało się przenieść klipu do Kosza: {e}"))?;
    if let Err(e) = crate::ulubione::ustaw(klip, false) {
        crate::dziennik::blad(&e);
    }
    Ok(())
}

/// Otwiera Eksplorator z zaznaczonym plikiem albo sam folder.
pub fn pokaz_w_eksploratorze(sciezka: &Path, zaznacz: bool) {
    let mut cmd = std::process::Command::new("explorer");
    if zaznacz {
        let mut arg = std::ffi::OsString::from("/select,");
        arg.push(sciezka);
        cmd.arg(arg);
    } else {
        cmd.arg(sciezka);
    }
    let _ = cmd.spawn();
}

/// Filtr obrazka pod kursorem: odcienie szarości rozjaśnione do środka skali (widać go na ciemnym
/// i jasnym tle), w połowie przezroczysty, z cienką, prawie niewidoczną szarą obwódką.
/// Same filtry LGPL (bez `eq` i `hue`), bo instalator dołącza ffmpeg na LGPL.
const FILTR_DUCHA: &str = "scale=200:-2,format=rgba,\
    colorchannelmixer=rr=.3:rg=.59:rb=.11:gr=.3:gg=.59:gb=.11:br=.3:bg=.59:bb=.11:aa=.5,\
    colorlevels=romin=.3:gomin=.3:bomin=.3:romax=.75:gomax=.75:bomax=.75,\
    pad=w=iw+12:h=ih+12:x=6:y=6:color=0x969696@0.2";

/// Mały, szary, półprzezroczysty obrazek (200 px) pokazywany pod kursorem przy przeciąganiu klipu.
pub fn obraz_przeciagania(klip: &Path) -> Option<PathBuf> {
    let m = miniatura(klip).ok()?;
    let maly = m.obraz.with_extension("szary.png");
    if !maly.is_file() {
        let _ = crate::ffmpeg::komenda()
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(&m.obraz)
            .args(["-vf", FILTR_DUCHA])
            .arg(&maly)
            .status();
    }
    maly.is_file().then_some(maly)
}

#[derive(Serialize)]
pub struct Info {
    pub dlugosc: f64,
    /// Liczba ścieżek dźwięku (3 = miks, gra, mikrofon; 4 = miks, gra, Discord i reszta, mikrofon)
    pub sciezki_audio: u32,
    /// Nazwy ścieżek dźwięku z pliku, po kolei (puste, gdy plik ich nie ma)
    pub nazwy_sciezek: Vec<String>,
    /// Znaczniki filmu (początki rozdziałów MP4) w sekundach
    pub znaczniki: Vec<f64>,
    /// Klatki na sekundę (do przewijania o jedną klatkę); 0 = nieznane
    pub fps: f64,
    /// Rozmiar obrazu w pikselach (do kadrowania); 0 = nieznany
    pub szerokosc: u32,
    pub wysokosc: u32,
    /// Czy ten ffmpeg umie zapisać animowany WebP
    pub webp: bool,
}

/// Długość, ścieżki dźwięku, FPS i rozmiar obrazu z opisu wejścia ffmpeg.
pub fn info(klip: &Path) -> Result<Info, String> {
    let wynik = crate::ffmpeg::komenda()
        .args(["-hide_banner", "-i"])
        .arg(klip)
        .output()
        .map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
    let opis = String::from_utf8_lossy(&wynik.stderr);
    let dlugosc = dlugosc_z_opisu(&opis).ok_or("Nie udało się odczytać długości klipu")?;
    let sciezki_audio = opis.lines().filter(|l| l.contains("Stream #") && l.contains("Audio:")).count() as u32;
    let (fps, szerokosc, wysokosc) = obraz_z_opisu(&opis);
    let nazwy_sciezek = nazwy_sciezek_z_opisu(&opis);
    let znaczniki = znaczniki_z_opisu(&opis);
    Ok(Info { dlugosc, sciezki_audio, nazwy_sciezek, znaczniki, fps, szerokosc, wysokosc, webp: crate::ffmpeg::ma_enkoder("libwebp_anim") })
}

/// Znaczniki z opisu ffmpeg: linie „Chapter #0:1: start 12.345000, end 20.000000”. Rozdział od zera to
/// „Początek” (MP4 zawsze ma rozdział od początku filmu), a nie znacznik.
fn znaczniki_z_opisu(opis: &str) -> Vec<f64> {
    opis.lines()
        .filter_map(|l| {
            let (_, reszta) = l.trim().strip_prefix("Chapter #")?.split_once("start ")?;
            reszta.split(',').next()?.trim().parse::<f64>().ok().filter(|s| s.is_finite() && *s > 0.001)
        })
        .collect()
}

/// Nazwy ścieżek dźwięku z opisu ffmpeg: pole „title”, a w MP4 „handler_name” z bloku Metadata pod
/// linią „Stream #0:N…: Audio:”. Ścieżka bez nazwy daje pusty napis.
fn nazwy_sciezek_z_opisu(opis: &str) -> Vec<String> {
    let mut nazwy: Vec<(Option<String>, Option<String>)> = Vec::new();
    let mut w_audio = false;
    for linia in opis.lines() {
        let t = linia.trim();
        if t.starts_with("Stream #") {
            w_audio = t.contains("Audio:");
            if w_audio {
                nazwy.push((None, None));
            }
            continue;
        }
        // Koniec opisu strumienia: rozdział albo inne wejście (Metadata strumienia jest wcięte o 4 spacje
        // w ffmpeg 6, a głębiej w nowszych)
        if !linia.starts_with("    ") || t.starts_with("Chapter #") {
            w_audio = false;
        }
        let (Some(ostatnia), true) = (nazwy.last_mut(), w_audio) else { continue };
        if let Some((klucz, wartosc)) = t.split_once(':') {
            let wartosc = wartosc.trim().to_string();
            match klucz.trim() {
                "title" => ostatnia.0 = Some(wartosc),
                "handler_name" => ostatnia.1 = Some(wartosc),
                _ => {}
            }
        }
    }
    // ffmpeg nadaje domyślne nazwy handlerów — to nie są nazwy ścieżek
    let domyslna = |n: &String| n.is_empty() || n == "SoundHandler" || n.starts_with("Core Media");
    nazwy.into_iter().map(|(t, h)| t.or(h.filter(|h| !domyslna(h))).unwrap_or_default()).collect()
}

/// FPS i rozmiar z linii "Stream #0:0: Video: h264 (Main), yuv420p(tv, bt709), 1920x1080, 20000 kb/s, 60 fps, ...".
fn obraz_z_opisu(opis: &str) -> (f64, u32, u32) {
    let Some(linia) = opis.lines().find(|l| l.contains("Stream #") && l.contains("Video:")) else {
        return (0.0, 0, 0);
    };
    let czesci: Vec<&str> = linia.split(',').map(str::trim).collect();
    let fps = czesci
        .iter()
        .find_map(|c| c.strip_suffix(" fps").and_then(|f| f.trim().parse::<f64>().ok()))
        .unwrap_or(0.0);
    let rozmiar = czesci.iter().find_map(|c| {
        let slowo = c.split_whitespace().next()?;
        let (w, h) = slowo.split_once('x')?;
        Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))
    });
    let (w, h) = rozmiar.unwrap_or((0, 0));
    (fps, w, h)
}

/// Wykres głośności jednej ścieżki dźwięku: `kubelki` wartości 0–255 (szczyt w danym kawałku klipu),
/// do rysowania ścieżek „Gra” i „Mikrofon” w edytorze. ffmpeg dekoduje ścieżkę do mono 4 kHz —
/// do wykresu wystarczy, a 10-minutowy klip to niecałe 5 MB próbek.
pub fn fala(klip: &Path, nr: u32, kubelki: usize) -> Result<Vec<u8>, String> {
    let wynik = crate::ffmpeg::komenda()
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(klip)
        .args(["-map", &format!("0:a:{nr}"), "-vn", "-ac", "1", "-ar", "4000", "-f", "s16le", "pipe:1"])
        .output()
        .map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
    if !wynik.status.success() {
        return Err("ffmpeg nie odczytał ścieżki dźwięku".into());
    }
    let probki: Vec<i16> = wynik.stdout.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
    Ok(szczyty(&probki, kubelki.clamp(1, 4000)))
}

/// Dzieli próbki na `kubelki` równych kawałków i z każdego bierze największe wychylenie (0–255).
fn szczyty(probki: &[i16], kubelki: usize) -> Vec<u8> {
    (0..kubelki)
        .map(|i| {
            let (od, do_) = (i * probki.len() / kubelki, (i + 1) * probki.len() / kubelki);
            let szczyt = probki[od..do_.max(od)].iter().map(|p| p.unsigned_abs() as u32).max().unwrap_or(0);
            (szczyt * 255 / 32768).min(255) as u8
        })
        .collect()
}

/// Jedna ścieżka dźwięku klipu jako osobny plik M4A (bez ponownego kodowania), do podglądu
/// głośności na żywo w edytorze. `nr` liczy ścieżki od 0 (0 = miks, 1 = gra, 2 = mikrofon).
pub fn dzwiek_podgladu(klip: &Path, nr: u32) -> Result<Vec<u8>, String> {
    let folder = std::env::temp_dir().join("Clipeon");
    let _ = std::fs::create_dir_all(&folder);
    // Osobny plik na każde wywołanie: okno pyta o kilka ścieżek naraz, a przy szybkiej zmianie klipu
    // dwa wywołania z tym samym `nr` nadpisywałyby sobie nawzajem plik
    static NUMER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let kolejny = NUMER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let plik = folder.join(format!("podglad-{}-{kolejny}.m4a", std::process::id()));
    let status = crate::ffmpeg::komenda()
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(klip)
        .args(["-map", &format!("0:a:{nr}"), "-vn", "-c:a", "copy", "-movflags", "+faststart", "-f", "mp4"])
        .arg(&plik)
        .status()
        .map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
    let dane = if status.success() { std::fs::read(&plik).map_err(|e| e.to_string()) } else { Err("ffmpeg nie wyciągnął ścieżki dźwięku".into()) };
    let _ = std::fs::remove_file(&plik);
    dane
}

/// Długość z linii "Duration: 00:00:30.18, ..." w opisie wejścia.
fn dlugosc_z_opisu(opis: &str) -> Option<f64> {
    opis.split("Duration: ").nth(1).and_then(|r| r.split(',').next()).and_then(|t| {
        let c: Vec<f64> = t.trim().split(':').filter_map(|x| x.parse().ok()).collect();
        (c.len() == 3).then(|| c[0] * 3600.0 + c[1] * 60.0 + c[2])
    })
}

#[cfg(test)]
mod testy {
    #[test]
    fn ikona_gry_ma_bezpieczna_nazwe_pliku() {
        let nazwa = |n: &str| super::plik_ikony(n).map(|p| p.file_name().unwrap().to_string_lossy().into_owned());
        assert_eq!(nazwa("Counter-Strike 2").as_deref(), Some("Counter-Strike 2.png"));
        assert_eq!(nazwa("Tom Clancy's: Siege / R6?").as_deref(), Some("Tom Clancy's_ Siege _ R6_.png"));
        assert_eq!(nazwa("Zażółć gęślą").as_deref(), Some("Zażółć gęślą.png"));
        // Kropka i spacja na końcu nazwy pliku w Windows znikają — obcinamy je od razu
        assert_eq!(nazwa("Gra. ").as_deref(), Some("Gra.png"));
        assert_eq!(nazwa("  "), None);
        assert_eq!(nazwa("..."), None);
        assert_eq!(nazwa("game4\0\0l").as_deref(), Some("game4 l.png"));
        assert!(super::plik_ikony("Gra").unwrap().parent().unwrap().ends_with("ikony"));
    }

    use super::{
        czysta_nazwa_pliku, lista, nazwa_gry_z_opisu, nazwy_sciezek_z_opisu, obraz_z_opisu, piksele_kadru, sprawdz_sciezke, sprawdz_wynik_w, szczyty, wlasna_nazwa, zmien_nazwe,
        usun_starsze, uruchom_z_limitem, znaczniki_z_opisu,
    };

    #[test]
    fn proces_z_limitem_oddaje_wyjscie_albo_jest_zabijany() {
        use std::time::{Duration, Instant};
        let mut echo = std::process::Command::new(if cfg!(windows) { "cmd" } else { "sh" });
        echo.args(if cfg!(windows) { ["/C", "echo hej"] } else { ["-c", "echo hej"] });
        let (wyjscie, _) = uruchom_z_limitem(echo, Instant::now() + Duration::from_secs(10)).expect("cmd nie ruszył");
        assert_eq!(String::from_utf8_lossy(&wyjscie).trim(), "hej");
        // Proces, który się nie mieści w limicie (ping / sleep trwa ~4-5 s), jest zabijany od razu po limicie
        let mut dlugi = std::process::Command::new(if cfg!(windows) { "ping" } else { "sleep" });
        dlugi.args(if cfg!(windows) { &["-n", "5", "127.0.0.1"][..] } else { &["5"][..] });
        let start = Instant::now();
        assert!(uruchom_z_limitem(dlugi, Instant::now() + Duration::from_millis(300)).is_none());
        assert!(start.elapsed() < Duration::from_secs(2), "czekał {:?}", start.elapsed());
    }

    #[test]
    fn kadr_dymka_z_surowej_klatki() {
        // Dwa piksele BGRA: niebieski i czerwony; kanał alfa z ffmpeg jest pomijany
        let bajty = [0xF0, 0x80, 0x10, 0xFF, 0x00, 0x00, 0xFF, 0xFF];
        assert_eq!(piksele_kadru(&bajty, 2, 1), Some(vec![0x0010_80F0, 0x00FF_0000]));
        // Ucięta klatka (ffmpeg przerwał) albo zły rozmiar = brak kadru, a nie krzywy obrazek
        assert_eq!(piksele_kadru(&bajty[..7], 2, 1), None);
        assert_eq!(piksele_kadru(&bajty, 1, 1), None);
        assert_eq!(piksele_kadru(&[], 0, 0), None);
    }

    /// Opis z prawdziwego ffmpeg 6 (wcięcia jak w oryginale): rozdziały, potem strumienie
    const OPIS_FFMPEG6: &str = "Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'wynik.mp4':
  Metadata:
    major_brand     : isom
  Duration: 00:00:10.03, start: 0.000000, bitrate: 333 kb/s
  Chapters:
    Chapter #0:0: start 0.000000, end 3.000000
      Metadata:
        title           : Początek
    Chapter #0:1: start 3.000000, end 7.000000
      Metadata:
        title           : Znacznik 1
    Chapter #0:2: start 7.250000, end 10.000000
      Metadata:
        title           : Znacznik 2
  Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p(progressive), 320x240, 30 fps (default)
    Metadata:
      handler_name    : VideoHandler
  Stream #0:1[0x2](und): Audio: aac (LC) (mp4a / 0x6134706D), 44100 Hz, mono, fltp, 69 kb/s (default)
    Metadata:
      handler_name    : Gra + mikrofon
  Stream #0:2[0x3](und): Audio: aac (LC) (mp4a / 0x6134706D), 44100 Hz, mono, fltp, 69 kb/s
    Metadata:
      handler_name    : Gra
  Stream #0:3[0x4](und): Audio: aac (LC) (mp4a / 0x6134706D), 44100 Hz, mono, fltp, 69 kb/s
    Metadata:
      handler_name    : Mikrofon
  Stream #0:4[0x5](eng): Data: bin_data (text / 0x74786574), 0 kb/s
    Metadata:
      handler_name    : SubtitleHandler
";

    #[test]
    fn znaczniki_i_nazwy_z_ffmpeg6() {
        assert_eq!(znaczniki_z_opisu(OPIS_FFMPEG6), [3.0, 7.25]);
        assert!(znaczniki_z_opisu("Duration: 00:00:01.00").is_empty());
        // Ścieżka rozdziałów (Data) nie jest ścieżką dźwięku, a tytuł rozdziału nie jest nazwą ścieżki
        assert_eq!(nazwy_sciezek_z_opisu(OPIS_FFMPEG6), ["Gra + mikrofon", "Gra", "Mikrofon"]);
    }

    #[test]
    fn nazwy_sciezek_z_opisu_ffmpeg() {
        let opis = "Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'klip.mp4':
  Metadata:
    title           : Cyberpunk 2077
  Duration: 00:00:30.02, start: 0.000000, bitrate: 20311 kb/s
  Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p(tv), 1920x1080, 60 fps
      Metadata:
        handler_name    : VideoHandler
  Stream #0:1[0x2](und): Audio: aac (LC) (mp4a / 0x6134706D), 48000 Hz, stereo, fltp, 160 kb/s (default)
      Metadata:
        handler_name    : Wszystko razem
        vendor_id       : [0][0][0][0]
  Stream #0:2[0x3](und): Audio: aac (LC) (mp4a / 0x6134706D), 48000 Hz, stereo, fltp, 160 kb/s
      Metadata:
        handler_name    : Gra
  Stream #0:3[0x4](und): Audio: aac (LC), 48000 Hz, stereo, fltp, 160 kb/s
      Metadata:
        handler_name    : Discord i reszta
  Stream #0:4[0x5](und): Audio: aac (LC), 48000 Hz, stereo, fltp, 160 kb/s
      Metadata:
        title           : Mikrofon
        handler_name    : SoundHandler
  Stream #0:5[0x6](und): Audio: aac (LC), 48000 Hz, stereo, fltp, 160 kb/s
      Metadata:
        handler_name    : SoundHandler
";
        assert_eq!(nazwy_sciezek_z_opisu(opis), ["Wszystko razem", "Gra", "Discord i reszta", "Mikrofon", ""]);
        assert!(nazwy_sciezek_z_opisu("Duration: 00:00:01.00").is_empty());
    }

    #[test]
    fn szczyty_fali() {
        // Cisza, potem głośno, potem ciszej — po jednym kubełku na każdą część
        let mut p = vec![0i16; 100];
        p.extend([i16::MIN; 100]);
        p.extend([-8192i16, 8192].repeat(50));
        assert_eq!(szczyty(&p, 3), vec![0, 255, 63]);
        // Więcej kubełków niż próbek i brak próbek nie wywracają programu
        assert_eq!(szczyty(&[16384], 4).len(), 4);
        assert_eq!(szczyty(&[], 5), vec![0; 5]);
    }

    #[test]
    fn fps_i_rozmiar_z_opisu() {
        let opis = "  Stream #0:0[0x1](und): Video: h264 (Main) (avc1 / 0x31637661), yuv420p(tv, bt709, progressive), 1920x1080 [SAR 1:1 DAR 16:9], 19861 kb/s, 60 fps, 60 tbr, 15360 tbn (default)";
        assert_eq!(obraz_z_opisu(opis), (60.0, 1920, 1080));
        let opis = "  Stream #0:0: Video: hevc (Main), yuv420p(tv), 2560x1440, 29.97 fps, 29.97 tbr";
        assert_eq!(obraz_z_opisu(opis), (29.97, 2560, 1440));
        assert_eq!(obraz_z_opisu("brak"), (0.0, 0, 0));
    }
    use std::path::PathBuf;

    /// Folder testowy z klipami: jeden luzem (jak w wersjach do 1.3.1) i jeden w podfolderze miesiąca.
    fn przyklad(nazwa: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("clipeon-test-{nazwa}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("2026-11")).unwrap();
        std::fs::write(folder.join("Clipeon_2026-10-01_12-00-00.mp4"), b"stary").unwrap();
        std::fs::write(folder.join("2026-11").join("Clipeon_2026-11-10_18-30-00.mp4"), b"nowy").unwrap();
        std::fs::write(folder.join("2026-11").join("notatka.txt"), b"nie klip").unwrap();
        folder
    }

    #[test]
    fn wlasna_nazwa_tylko_od_uzytkownika() {
        assert_eq!(wlasna_nazwa("Clipeon_2026-11-10_18-30-00"), "");
        assert_eq!(wlasna_nazwa("Clipeon_Pulpit_2026-11-10_18-30-00_cut_2"), "");
        assert_eq!(wlasna_nazwa("Clipeon_Film_2026-11-10_18-30-00"), "");
        assert_eq!(wlasna_nazwa("Clipeon_Film_Finał rankedu"), "Finał rankedu");
        assert_eq!(wlasna_nazwa("Ace na Mirage"), "Ace na Mirage");
        assert_eq!(wlasna_nazwa("2026-12-24 wigilia"), "2026-12-24 wigilia");
        assert_eq!(czysta_nazwa_pliku("  ace: 1v5? ").unwrap(), "ace 1v5");
        assert_eq!(czysta_nazwa_pliku("koniec...").unwrap(), "koniec");
        assert!(czysta_nazwa_pliku(" /?* ").is_err());
        assert!(czysta_nazwa_pliku("con").is_err());
        assert!(czysta_nazwa_pliku("COM1.txt").is_err());
        assert!(czysta_nazwa_pliku("Console").is_ok());
    }

    #[test]
    fn zmiana_nazwy_zostawia_film_w_filmach() {
        let folder = przyklad("nazwa");
        let film = folder.join("Clipeon_Film_2026-11-10_18-00-00.mp4");
        std::fs::write(&film, b"film").unwrap();
        let nowy = zmien_nazwe(&film, "Finał").unwrap();
        assert_eq!(nowy, folder.join("Clipeon_Film_Finał.mp4"));
        assert!(nowy.exists() && !film.exists());
        let klip = folder.join("Clipeon_2026-10-01_12-00-00.mp4");
        let ace = zmien_nazwe(&klip, "Ace").unwrap();
        assert_eq!(ace, folder.join("Ace.mp4"));
        // Zajęta nazwa i ta sama nazwa
        std::fs::write(folder.join("Zajety.mp4"), b"x").unwrap();
        assert_eq!(zmien_nazwe(&ace, "Zajety").unwrap_err(), "Taka nazwa już jest");
        assert_eq!(zmien_nazwe(&ace, "Ace").unwrap(), ace);
        let lista = lista(&folder);
        assert!(lista.iter().any(|k| k.film && k.wlasna == "Finał"));
        assert!(lista.iter().any(|k| !k.film && k.wlasna == "Ace"));
        assert!(lista.iter().any(|k| k.wlasna.is_empty()));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn lista_widzi_klipy_luzem_i_w_podfolderach() {
        let folder = przyklad("lista");
        let klipy = lista(&folder);
        assert_eq!(klipy.len(), 2, "{:?}", klipy.iter().map(|k| &k.nazwa).collect::<Vec<_>>());
        assert!(klipy.iter().any(|k| k.nazwa == "Clipeon_2026-11-10_18-30-00.mp4"));
        assert!(klipy.iter().any(|k| k.nazwa == "Clipeon_2026-10-01_12-00-00.mp4"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn sciezka_tylko_z_folderu_klipow_i_jednego_poziomu_nizej() {
        let folder = przyklad("sciezka");
        let luzem = folder.join("Clipeon_2026-10-01_12-00-00.mp4");
        let w_miesiacu = folder.join("2026-11").join("Clipeon_2026-11-10_18-30-00.mp4");
        assert!(sprawdz_sciezke(&folder, &luzem).is_ok());
        assert!(sprawdz_sciezke(&folder, &w_miesiacu).is_ok());
        // Dwa poziomy niżej to już nie jest nasz klip
        let glebiej = folder.join("2026-11").join("glebiej");
        std::fs::create_dir_all(&glebiej).unwrap();
        let obcy = glebiej.join("Clipeon_2026-11-10_18-30-01.mp4");
        std::fs::write(&obcy, b"obcy").unwrap();
        assert!(sprawdz_sciezke(&folder, &obcy).is_err());
        // Plik spoza folderu klipów też nie
        let poza = std::env::temp_dir().join(format!("clipeon-obcy-{}.mp4", std::process::id()));
        std::fs::write(&poza, b"obcy").unwrap();
        assert!(sprawdz_sciezke(&folder, &poza).is_err());
        // Nie-MP4 w folderze klipów
        assert!(sprawdz_sciezke(&folder, &folder.join("2026-11").join("notatka.txt")).is_err());
        let _ = std::fs::remove_file(&poza);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn przeciagany_plik_z_wlasnego_folderu() {
        let folder = przyklad("przeciaganie");
        let przeciaganie = folder.with_extension("przeciaganie");
        let _ = std::fs::remove_dir_all(&przeciaganie);
        std::fs::create_dir_all(przeciaganie.join("glebiej")).unwrap();
        let przyciety = przeciaganie.join("Clipeon_2026-11-10_18-30-00_cut.mp4");
        std::fs::write(&przyciety, b"przyciety").unwrap();
        std::fs::write(przeciaganie.join("notatka.txt"), b"nie klip").unwrap();
        std::fs::write(przeciaganie.join("glebiej").join("klip.mp4"), b"glebiej").unwrap();
        // Klip z biblioteki i plik przygotowany do przeciągnięcia przechodzą
        assert!(sprawdz_wynik_w(&folder, &przeciaganie, &folder.join("Clipeon_2026-10-01_12-00-00.mp4")).is_ok());
        assert!(sprawdz_wynik_w(&folder, &przeciaganie, &przyciety).is_ok());
        // W folderze przeciągania: bez podfolderów i tylko klipy
        assert!(sprawdz_wynik_w(&folder, &przeciaganie, &przeciaganie.join("glebiej").join("klip.mp4")).is_err());
        assert!(sprawdz_wynik_w(&folder, &przeciaganie, &przeciaganie.join("notatka.txt")).is_err());
        // Biblioteka nie widzi plików do przeciągania
        assert!(sprawdz_sciezke(&folder, &przyciety).is_err());
        let _ = std::fs::remove_dir_all(&przeciaganie);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn stare_pliki_do_przeciagania_znikaja() {
        let folder = std::env::temp_dir().join(format!("clipeon-test-stare-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let (stary, nowy) = (folder.join("stary.mp4"), folder.join("nowy.mp4"));
        std::fs::write(&stary, b"stary").unwrap();
        std::fs::write(&nowy, b"nowy").unwrap();
        let dzien = std::time::Duration::from_secs(24 * 3600);
        let wczoraj = std::time::SystemTime::now() - dzien - std::time::Duration::from_secs(60);
        std::fs::File::options().write(true).open(&stary).unwrap().set_modified(wczoraj).unwrap();
        assert_eq!(usun_starsze(&folder, dzien), 1);
        assert!(!stary.exists() && nowy.exists());
        // Brak folderu nie jest błędem
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(usun_starsze(&folder, dzien), 0);
    }

    #[test]
    fn nazwa_gry_tylko_z_metadanych_pliku() {
        let opis = "Input #0, mov,mp4,\n  Metadata:\n    title           : Cyberpunk 2077\n  Duration: 00:00:30.18, start: 0.0\n    Stream #0:1(und): Audio: aac\n    Metadata:\n      title           : Gra + mikrofon\n";
        assert_eq!(nazwa_gry_z_opisu(opis).as_deref(), Some("Cyberpunk 2077"));
        let bez = "Input #0, mov,mp4,\n  Duration: 00:00:30.18\n    Metadata:\n      title           : Gra + mikrofon\n";
        assert_eq!(nazwa_gry_z_opisu(bez), None);
    }
}
