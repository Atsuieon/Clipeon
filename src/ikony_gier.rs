// Ikona gry po samej nazwie. Klipy sprzed 1.5.6 (i gry, które od aktualizacji nie były jeszcze na
// wierzchu) mają w metadanych tylko nazwę gry, bez ścieżki do .exe. Ikonę szukamy wtedy tam, gdzie
// Windows i launchery ją zostawiają: w działających programach (opis pliku = nazwa z klipu) i w skrótach
// menu Start i pulpitu (.lnk od instalatorów, .url od Steama z polem IconFile).
use std::path::{Path, PathBuf};

/// Plik z ikoną i jej numer w pliku.
#[derive(Debug, PartialEq)]
pub struct Zrodlo {
    pub plik: String,
    pub indeks: i32,
}

/// Skąd wziąć ikonę programu o tej nazwie (None, gdy nic nie pasuje).
pub fn znajdz(nazwa: &str) -> Option<Zrodlo> {
    let klucz = uprosc(nazwa);
    if klucz.chars().count() < 2 {
        return None;
    }
    // Działający program: jego opis albo nazwa pliku to dokładnie nazwa z klipu
    let (programy, skroty) = spis();
    for (sciezka, opis) in programy.iter() {
        let plik = Path::new(&sciezka).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if opis.as_deref().is_some_and(|o| uprosc(o) == klucz) || uprosc(&plik) == klucz {
            return Some(Zrodlo { plik: sciezka.clone(), indeks: 0 });
        }
    }
    let skrot = najlepszy(&klucz, skroty.iter().map(|p| (p, p.file_stem().unwrap_or_default().to_string_lossy())))?;
    ikona_skrotu(skrot)
}

type Programy = Vec<(String, Option<String>)>;

/// Działające programy i skróty — zbierane raz na 30 s: biblioteka pyta o ikony wielu gier naraz,
/// a odczyt opisów kilkuset plików .exe za każdym razem kosztowałby niepotrzebnie.
fn spis() -> (std::sync::Arc<Programy>, std::sync::Arc<Vec<PathBuf>>) {
    use crate::Zablokuj;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    type Spis = (Instant, Arc<Programy>, Arc<Vec<PathBuf>>);
    static SPIS: Mutex<Option<Spis>> = Mutex::new(None);
    let mut spis = SPIS.zablokuj();
    if let Some((kiedy, p, s)) = spis.as_ref()
        && kiedy.elapsed() < Duration::from_secs(30)
    {
        return (p.clone(), s.clone());
    }
    let nowy = (Instant::now(), Arc::new(crate::gra::dzialajace_programy()), Arc::new(skroty()));
    let wynik = (nowy.1.clone(), nowy.2.clone());
    *spis = Some(nowy);
    wynik
}

/// Najlepiej pasujący skrót: ta sama nazwa, potem nazwa skrótu zaczynająca się od nazwy gry (albo odwrotnie),
/// na końcu zawierająca ją. Skróty do odinstalowania, stron i instrukcji nie wchodzą w grę.
fn najlepszy<'a, T>(klucz: &str, kandydaci: impl Iterator<Item = (T, std::borrow::Cow<'a, str>)>) -> Option<T> {
    const OBOK: &[&str] = &["uninstall", "odinstaluj", "readme", "manual", "website", "support", "help", "pomoc", "license", "licencja"];
    let mut wynik: Option<(u8, usize, T)> = None;
    for (co, nazwa) in kandydaci {
        let n = uprosc(&nazwa);
        if n.is_empty() || OBOK.iter().any(|o| n.contains(o)) {
            continue;
        }
        let krotszy = n.len().min(klucz.len());
        let ocena = if n == klucz {
            3
        } else if krotszy >= 5 && (n.starts_with(klucz) || klucz.starts_with(&n)) {
            2
        } else if krotszy >= 6 && (n.contains(klucz) || klucz.contains(&n)) {
            1
        } else {
            continue;
        };
        let roznica = n.len().abs_diff(klucz.len());
        if wynik.as_ref().is_none_or(|(o, r, _)| ocena > *o || (ocena == *o && roznica < *r)) {
            wynik = Some((ocena, roznica, co));
        }
    }
    wynik.map(|(_, _, co)| co)
}

/// Nazwa do porównań: małe litery i cyfry, bez spacji, znaków ™/® i interpunkcji.
fn uprosc(tekst: &str) -> String {
    tekst.chars().filter(|z| z.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Skróty z menu Start (wspólnego i użytkownika) i z pulpitów.
fn skroty() -> Vec<PathBuf> {
    let env = |n: &str| std::env::var_os(n).map(PathBuf::from);
    let foldery = [
        env("ProgramData").map(|p| p.join(r"Microsoft\Windows\Start Menu\Programs")),
        env("APPDATA").map(|p| p.join(r"Microsoft\Windows\Start Menu\Programs")),
        env("USERPROFILE").map(|p| p.join("Desktop")),
        env("PUBLIC").map(|p| p.join("Desktop")),
        env("OneDrive").map(|p| p.join("Desktop")),
    ];
    let mut wynik = Vec::new();
    for f in foldery.into_iter().flatten() {
        zbierz(&f, 0, &mut wynik);
    }
    wynik
}

fn zbierz(folder: &Path, glebokosc: u8, wynik: &mut Vec<PathBuf>) {
    let Ok(wpisy) = std::fs::read_dir(folder) else { return };
    for w in wpisy.flatten() {
        let p = w.path();
        if w.file_type().is_ok_and(|t| t.is_dir()) {
            if glebokosc < 4 {
                zbierz(&p, glebokosc + 1, wynik);
            }
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url")) {
            wynik.push(p);
        }
    }
}

/// Plik i numer ikony ze skrótu.
fn ikona_skrotu(skrot: &Path) -> Option<Zrodlo> {
    if skrot.extension().is_some_and(|e| e.eq_ignore_ascii_case("url")) {
        return ikona_z_url(&std::fs::read_to_string(skrot).ok()?);
    }
    ikona_z_lnk(skrot)
}

/// Skrót internetowy (Steam: `IconFile=…\steam\games\<numer>.ico`, `IconIndex=0`).
fn ikona_z_url(tresc: &str) -> Option<Zrodlo> {
    let pole = |nazwa: &str| {
        tresc.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            k.trim().eq_ignore_ascii_case(nazwa).then(|| v.trim().to_string())
        })
    };
    let plik = rozwin(&pole("IconFile")?);
    if plik.is_empty() {
        return None;
    }
    Some(Zrodlo { plik, indeks: pole("IconIndex").and_then(|i| i.parse().ok()).unwrap_or(0) })
}

/// Skrót .lnk: ikona ustawiona w skrócie, a bez niej — plik, na który wskazuje.
fn ikona_z_lnk(skrot: &Path) -> Option<Zrodlo> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, IPersistFile, STGM_READ};
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows::core::{HSTRING, Interface};
    unsafe {
        // Wątek mógł już mieć COM w innym trybie — wtedy i tak da się go używać
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(skrot.as_os_str()), STGM_READ).ok()?;
        let mut bufor = [0u16; 520];
        let mut indeks = 0i32;
        if link.GetIconLocation(&mut bufor, &mut indeks).is_ok() {
            let plik = rozwin(&crate::tekst_utf16(&bufor));
            if !plik.is_empty() {
                return Some(Zrodlo { plik, indeks });
            }
        }
        let mut bufor = [0u16; 520];
        link.GetPath(&mut bufor, std::ptr::null_mut(), 0).ok()?;
        let plik = rozwin(&crate::tekst_utf16(&bufor));
        (!plik.is_empty()).then_some(Zrodlo { plik, indeks: 0 })
    }
}

/// Rozwija zmienne środowiska w ścieżce (%ProgramFiles%\…, %SystemRoot%\…).
fn rozwin(sciezka: &str) -> String {
    let mut wynik = String::new();
    let mut reszta = sciezka.trim().trim_matches('"');
    while let Some(i) = reszta.find('%') {
        wynik.push_str(&reszta[..i]);
        let po = &reszta[i + 1..];
        match po.find('%') {
            Some(j) => {
                let nazwa = &po[..j];
                match std::env::var(nazwa) {
                    Ok(v) if !nazwa.is_empty() => wynik.push_str(&v),
                    _ => {
                        wynik.push('%');
                        wynik.push_str(nazwa);
                        wynik.push('%');
                    }
                }
                reszta = &po[j + 1..];
            }
            None => {
                wynik.push('%');
                reszta = po;
            }
        }
    }
    wynik.push_str(reszta);
    wynik
}

#[cfg(test)]
mod testy {
    use super::*;

    fn wybierz(klucz: &str, nazwy: &[&'static str]) -> Option<&'static str> {
        najlepszy(&uprosc(klucz), nazwy.iter().map(|n| (*n, std::borrow::Cow::Borrowed(*n))))
    }

    #[test]
    fn skrot_o_tej_samej_nazwie_wygrywa() {
        let skroty = ["Uninstall VALORANT", "VALORANT", "Riot Client", "VALORANT Website"];
        assert_eq!(wybierz("VALORANT", &skroty), Some("VALORANT"));
        assert_eq!(wybierz("Counter-Strike 2", &["Counter-Strike 2", "Counter-Strike Source"]), Some("Counter-Strike 2"));
        // Opis pliku bywa dłuższy albo krótszy od nazwy skrótu
        assert_eq!(wybierz("Cyberpunk 2077®", &["Cyberpunk 2077", "GOG GALAXY"]), Some("Cyberpunk 2077"));
        assert_eq!(wybierz("Minecraft Launcher", &["Minecraft"]), Some("Minecraft"));
        assert_eq!(wybierz("Google Chrome", &["Google Chrome", "Google Docs"]), Some("Google Chrome"));
    }

    #[test]
    fn krotkie_i_obce_nazwy_nie_pasuja() {
        assert_eq!(wybierz("Gra", &["Gra o tron", "Graj"]), None);
        assert_eq!(wybierz("Valorant", &["Uninstall VALORANT", "Discord"]), None);
        assert_eq!(wybierz("Rust", &["Rustler", "RustRover"]), None);
        assert_eq!(wybierz("Fortnite", &[]), None);
    }

    #[test]
    fn ikona_ze_skrotu_steama() {
        let url = "[{000214A0-0000-0000-C000-000000000046}]\r\nProp3=19,0\r\n[InternetShortcut]\r\nIDList=\r\nIconIndex=0\r\nURL=steam://rungameid/730\r\nIconFile=C:\\Program Files (x86)\\Steam\\steam\\games\\8dbc71957312bbd3baea65848b545be9eae2a355.ico\r\n";
        assert_eq!(
            ikona_z_url(url),
            Some(Zrodlo { plik: r"C:\Program Files (x86)\Steam\steam\games\8dbc71957312bbd3baea65848b545be9eae2a355.ico".into(), indeks: 0 })
        );
        assert_eq!(ikona_z_url("[InternetShortcut]\nURL=https://example.com\n"), None);
    }

    #[test]
    fn zmienne_srodowiska_w_sciezce() {
        let windows = std::env::var("SystemRoot").unwrap_or_default();
        if !windows.is_empty() {
            assert_eq!(rozwin(r"%SystemRoot%\explorer.exe"), format!(r"{windows}\explorer.exe"));
        }
        assert_eq!(rozwin(r"%NIE_MA_TAKIEJ_ZMIENNEJ_X%\a.exe"), r"%NIE_MA_TAKIEJ_ZMIENNEJ_X%\a.exe");
        assert_eq!(rozwin("\"C:\\Gry\\gra.exe\""), r"C:\Gry\gra.exe");
        assert_eq!(rozwin("100%"), "100%");
    }

    #[test]
    fn ikona_eksploratora_znajduje_sie_po_nazwie() {
        // explorer.exe zawsze działa na Windowsie z pulpitem; w CI bywa bez pulpitu — wtedy nic nie sprawdzamy
        if let Some((sciezka, opis)) = crate::gra::dzialajace_programy()
            .into_iter()
            .find(|(s, o)| s.to_ascii_lowercase().ends_with(r"\explorer.exe") && o.is_some())
        {
            let z = znajdz(&opis.unwrap()).expect("brak ikony działającego Eksploratora");
            assert!(crate::gra::ikona_png_z(&z.plik, z.indeks, 48).is_some(), "{sciezka}: {z:?}");
        }
    }
}
