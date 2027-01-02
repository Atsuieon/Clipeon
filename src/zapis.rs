// Zapis klipu: pakiety z bufora -> MP4 (faststart) bez ponownego kodowania obrazu.
use crate::Zablokuj;
use crate::bufor::Pakiet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;

/// Zapisany klip: plik i długość w sekundach.
pub struct Zapisany {
    pub plik: PathBuf,
    pub sekundy: f64,
}

/// Zapisuje klip. `audio` to nazwane ścieżki dźwięku (Gra, Mikrofon).
/// Przy dwóch klip dostaje trzy ścieżki: miks (pierwsza — odtwarzacze zwykle grają tylko ją),
/// samą grę i sam mikrofon (do późniejszej zmiany głośności w edytorze). `podpis` = znak Clipeona
/// w metadanych pliku (ustawienie „Podpis Clipeona w pliku”). `miks` = ramki miksu liczonego na żywo
/// (mikser.rs): gdy pokrywa cały klip, idzie do pliku bez kodowania.
#[allow(clippy::too_many_arguments)]
pub fn zapisz(
    folder: &Path,
    przedrostek: &str,
    fps: u32,
    format_wideo: &str,
    wideo: Vec<Pakiet>,
    audio: Vec<(&'static str, Vec<Pakiet>)>,
    miks: Option<Vec<Pakiet>>,
    gra: Option<String>,
    podpis: bool,
) -> Result<Zapisany, String> {
    static ZAPIS: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _kolejka = ZAPIS.zablokuj();
    let start = Instant::now();

    // Klip zaczyna się od klatki kluczowej
    let pierwsza = wideo.iter().position(|p| p.klucz).ok_or("Nie ma jeszcze czego zapisać — poczekaj kilka sekund")?;
    let wideo = &wideo[pierwsza..];
    let poczatek = wideo[0].czas;

    // Dźwięk z tego samego przedziału czasu (pierwsza ramka nie wcześniej niż obraz). Gdy w obrazie są
    // przerwy (nagrywanie wznawiało się po chwilowej utracie ekranu), obraz w pliku idzie klatka po klatce
    // bez nich — dźwięk z przerw wycinamy, żeby dalej zgadzał się z obrazem.
    let okres = 10_000_000 / fps.max(1) as i64;
    let czasy: Vec<i64> = wideo.iter().map(|p| p.czas).collect();
    let sciezki: Vec<(&str, i64, Vec<&Pakiet>)> = audio
        .iter()
        .filter_map(|(n, a)| {
            let ramka = dlugosc_ramki_aac(a.first()?);
            let (przesuniecie, ramki) = dzwiek_do_obrazu(&czasy, okres, a.iter().collect(), ramka);
            (!ramki.is_empty()).then_some((*n, przesuniecie, ramki))
        })
        .collect();
    // Miks na żywo tylko wtedy, gdy pasuje do ścieżek co do ramki — inaczej miks po staremu
    let gotowy_miks = miks.as_ref().filter(|_| sciezki.len() >= 2).and_then(|m| {
        let ramka = dlugosc_ramki_aac(m.first()?);
        let (przesuniecie, ramki) = dzwiek_do_obrazu(&czasy, okres, m.iter().collect(), ramka);
        let (najwczesniej, najdluzej) = (
            sciezki.iter().map(|(_, p, _)| *p).min()?,
            sciezki.iter().map(|(_, _, a)| a.len()).max()?,
        );
        let pasuje = miks_pasuje(&czasy, okres, &ramki, przesuniecie, ramka, najwczesniej, najdluzej);
        if !pasuje {
            crate::dziennik::info("Miks na żywo nie pokrywa całego klipu — miksuję przy zapisie");
        }
        pasuje.then(|| (przesuniecie, ramki.iter().map(|p| &p.dane[..]).collect::<Vec<_>>().concat()))
    });
    let przerwy = przerwy_w_obrazie(&czasy, okres);
    if przerwy > 0 {
        crate::dziennik::info(&format!("Klip ma {przerwy} przerw(y) w obrazie (nagrywanie się wznawiało) — dźwięk dopasowany"));
    }

    // Klipy lądują w podfolderze miesiąca (2026-11), żeby folder nie puchł bez końca
    let znacznik = znacznik_czasu();
    let folder_miesiaca = folder.join(miesiac(&znacznik));
    std::fs::create_dir_all(&folder_miesiaca)
        .map_err(|e| format!("Nie mogę utworzyć {}: {e}", folder_miesiaca.display()))?;
    // Miejsce na dysku: faststart przepisuje plik drugi raz, więc potrzeba ok. 2× rozmiaru klipu
    let rozmiar_danych: u64 = wideo.iter().map(|p| p.dane.len() as u64).sum::<u64>()
        + sciezki.iter().flat_map(|(_, _, a)| a.iter()).map(|p| p.dane.len() as u64).sum::<u64>();
    sprawdz_miejsce(folder, rozmiar_danych * 2 + 64 * 1024 * 1024)?;
    let plik = nowa_nazwa(&folder_miesiaca, przedrostek, &znacznik);
    // Najpierw do pliku tymczasowego (bez .mp4, więc nie pojawi się w bibliotece); nazwa docelowa
    // dopiero po udanym zapisie — przerwany zapis (brak miejsca, awaria) nie zostawi uszkodzonego klipu
    let tymczasowy = plik.with_extension("mp4.tmp");

    // Dźwięk idzie przez małe pliki tymczasowe (ADTS), obraz przez stdin ffmpeg
    let nazwy: Vec<&str> = sciezki.iter().map(|(n, _, _)| *n).collect();
    let mut wejscia = Vec::new();
    let wynik = (|| {
        for (i, (_, przesuniecie, sciezka)) in sciezki.iter().enumerate() {
            let tmp = std::env::temp_dir().join(format!("clipeon-{}-{poczatek}-{i}.aac", std::process::id()));
            let dane = sciezka.iter().map(|p| &p.dane[..]).collect::<Vec<_>>().concat();
            std::fs::write(&tmp, &dane).map_err(|e| format!("Nie mogę zapisać pliku tymczasowego: {e}"))?;
            // Przesunięcie dźwięku względem pierwszej klatki obrazu (synchronizacja po QPC)
            wejscia.push(crate::miks::Wejscie { plik: tmp, przesuniecie: *przesuniecie as f64 / 1e7, dane });
        }
        let gotowy = match &gotowy_miks {
            Some((przesuniecie, dane)) => {
                let tmp = std::env::temp_dir().join(format!("clipeon-{}-{poczatek}-miks.aac", std::process::id()));
                std::fs::write(&tmp, dane).map_err(|e| format!("Nie mogę zapisać pliku tymczasowego: {e}"))?;
                Some(crate::miks::Wejscie { plik: tmp, przesuniecie: *przesuniecie as f64 / 1e7, dane: Vec::new() })
            }
            None => None,
        };
        let sklad = Sklad {
            format_wideo,
            fps,
            wideo,
            wejscia: &wejscia,
            nazwy: &nazwy,
            ramek_dzwieku: sciezki.iter().map(|(_, _, a)| a.len() as u64).collect(),
            gra: gra.as_deref(),
            podpis,
            cel: &tymczasowy,
            gotowy_miks: gotowy.as_ref(),
        };
        // Szybko: miks kodowany równolegle i plik zapisany za jednym razem. Gdyby coś poszło nie tak
        // (np. zapora zablokowała lokalne gniazdo) — zwykły sposób, wolniejszy, ale sprawdzony.
        let skladanie = Instant::now();
        let przygotowanie = start.elapsed().as_secs_f64();
        sklad.zloz(true).map(|miks| (przygotowanie, miks, skladanie.elapsed().as_secs_f64())).or_else(|e| {
            crate::dziennik::info(&format!("Szybki zapis klipu nie wyszedł ({e}) — zapisuję zwykłym sposobem"));
            let _ = std::fs::remove_file(&tymczasowy);
            sklad.zloz(false).map(|miks| (przygotowanie, miks, skladanie.elapsed().as_secs_f64()))
        })
    })();
    for w in &wejscia {
        let _ = std::fs::remove_file(&w.plik);
    }
    if gotowy_miks.is_some() {
        let _ = std::fs::remove_file(std::env::temp_dir().join(format!("clipeon-{}-{poczatek}-miks.aac", std::process::id())));
    }
    let wynik = wynik.and_then(|etapy| {
        std::fs::rename(&tymczasowy, &plik).map_err(|e| format!("Nie udało się nadać nazwy klipowi: {e}")).map(|()| etapy)
    });
    let (przygotowanie, miks, skladanie) = match wynik {
        Ok(etapy) => etapy,
        Err(e) => {
            let _ = std::fs::remove_file(&tymczasowy);
            // Brak miejsca w trakcie zapisu: czytelny komunikat zamiast błędu ffmpeg
            if wolne_miejsce(folder).is_some_and(|w| w < 64 * 1024 * 1024) {
                return Err(format!("Za mało miejsca na dysku z folderem {} — zwolnij miejsce", folder.display()));
            }
            return Err(e);
        }
    };

    let rozmiar = std::fs::metadata(&plik).map(|m| m.len()).unwrap_or(0);
    let sekundy = wideo.len() as f64 / fps as f64;
    let opis_miksu = if gotowy_miks.is_some() { "miks na żywo".to_string() } else { format!("miks {miks:.2} s") };
    crate::dziennik::info(&format!(
        "Zapisano klip: {} ({:.1} s, {:.1} MB, ścieżek dźwięku: {}) w {:.2} s (przygotowanie {:.2} s, {opis_miksu}, składanie {:.2} s)",
        plik.display(),
        sekundy,
        rozmiar as f64 / 1e6,
        sciezki.len(),
        start.elapsed().as_secs_f64(),
        przygotowanie,
        skladanie - miks
    ));
    Ok(Zapisany { plik, sekundy })
}

/// Najdłuższe czekanie na szybki miks dźwięku (zwykle ok. 0,2 s).
const LIMIT_MIKSU: std::time::Duration = std::time::Duration::from_millis(1200);

/// Stary miks (kawałki w osobnych procesach) z prawdziwym limitem czasu. Do 1.6.5 limit sprawdzała
/// dopiero pętla czekająca na procesy, a co czwarty zapis stawał na 5 s jeszcze przy ich uruchamianiu —
/// teraz po `LIMIT_MIKSU` idziemy dalej (miks filtrem przy składaniu), a spóźniony wątek sprząta po sobie.
fn zakoduj_z_limitem(wejscia: &[crate::miks::Wejscie], ramek: u64) -> Result<Vec<u8>, String> {
    let kopia = wejscia.to_vec();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(crate::miks::zakoduj(&kopia, ramek, LIMIT_MIKSU));
    });
    rx.recv_timeout(LIMIT_MIKSU + std::time::Duration::from_millis(100))
        .unwrap_or_else(|_| Err(format!("miks nie skończył się w {:.1} s", LIMIT_MIKSU.as_secs_f64())))
}

/// Wszystko, czego ffmpeg potrzebuje do złożenia pliku klipu.
struct Sklad<'a> {
    format_wideo: &'a str,
    fps: u32,
    wideo: &'a [Pakiet],
    wejscia: &'a [crate::miks::Wejscie],
    nazwy: &'a [&'a str],
    ramek_dzwieku: Vec<u64>,
    gra: Option<&'a str>,
    podpis: bool,
    cel: &'a Path,
    /// Miks policzony na żywo (plik ADTS i przesunięcie): doklejany bez kodowania
    gotowy_miks: Option<&'a crate::miks::Wejscie>,
}

impl Sklad<'_> {
    /// Składa plik. Miks na żywo (`gotowy_miks`) idzie do pliku jak jest. Bez niego szybko: miks
    /// zakodowany wcześniej kawałkami naraz (`miks.rs`, gotowy plik ADTS)
    /// i spis treści MP4 od razu na początku pliku (`-moov_size`) — bez przepisywania całego pliku
    /// drugi raz, jak robi `+faststart`. Gdy miks nie wyjdzie w `LIMIT_MIKSU`, filtr amix w tym samym
    /// ffmpeg (wolniej, ale bez czekania na zawieszony proces). Zwraca czas kodowania miksu.
    fn zloz(&self, szybko: bool) -> Result<f64, String> {
        let mut cmd = crate::ffmpeg::komenda_pilna();
        cmd.args(["-hide_banner", "-loglevel", "error", "-n"])
            .args(["-fflags", "+genpts", "-f", self.format_wideo, "-framerate", &self.fps.to_string(), "-i", "-"]);
        for w in self.wejscia {
            cmd.args(["-itsoffset", &format!("{:.6}", w.przesuniecie), "-f", "aac", "-i"]).arg(&w.plik);
        }
        let ramek_miksu = self.ramek_dzwieku.iter().copied().max().unwrap_or(0);
        let poczatek_miksu = Instant::now();
        // Miks na żywo: tylko dokładamy gotowy plik (bez kodowania, bez dodatkowych procesów)
        let na_zywo = match (self.wejscia, self.gotowy_miks) {
            ([_, _, ..], Some(g)) => {
                cmd.args(["-itsoffset", &format!("{:.6}", g.przesuniecie), "-f", "aac", "-i"]).arg(&g.plik);
                true
            }
            _ => false,
        };
        let miks = match self.wejscia {
            _ if na_zywo => None,
            [pierwsza, _, ..] if szybko => match zakoduj_z_limitem(self.wejscia, ramek_miksu) {
                Ok(dane) => {
                    let plik = pierwsza.plik.with_extension("miks.aac");
                    std::fs::write(&plik, dane).map_err(|e| format!("Nie mogę zapisać pliku tymczasowego: {e}"))?;
                    // Miks ma te same czasy co pierwsza ścieżka (jak filtr amix przy zwykłym zapisie)
                    cmd.args(["-itsoffset", &format!("{:.6}", pierwsza.przesuniecie), "-f", "aac", "-i"]).arg(&plik);
                    Some(plik)
                }
                Err(e) => {
                    crate::dziennik::info(&format!("Szybki miks dźwięku nie wyszedł ({e}) — miksuję przy składaniu"));
                    None
                }
            },
            _ => None,
        };
        let czas_miksu = poczatek_miksu.elapsed().as_secs_f64();
        cmd.args(["-map", "0:v", "-c:v", "copy"]);
        let jest_miks = miks.is_some() || na_zywo;
        mapuj_dzwiek(&mut cmd, self.nazwy, jest_miks.then_some(self.wejscia.len() + 1));
        // Nazwa gry zostaje w metadanych pliku (biblioteka pokazuje ją przy klipie)
        cmd.args(crate::ffmpeg::tytul(self.gra));
        cmd.args(crate::ffmpeg::podpis(self.podpis));
        if szybko {
            let pakietow = self.wideo.len() as u64 + self.ramek_dzwieku.iter().sum::<u64>() + if jest_miks { ramek_miksu } else { 0 };
            cmd.args(["-moov_size", &zapas_spisu(pakietow).to_string()]);
        } else {
            cmd.args(["-movflags", "+faststart"]);
        }
        cmd.args(["-f", "mp4"]).arg(self.cel).stdin(Stdio::piped());
        let wynik = self.uruchom(cmd);
        if let Some(plik) = miks {
            let _ = std::fs::remove_file(plik);
        }
        wynik.map(|()| czas_miksu)
    }

    fn uruchom(&self, mut cmd: std::process::Command) -> Result<(), String> {
        let mut ffmpeg = crate::ffmpeg::uruchom_pilnie(&mut cmd).map_err(|e| crate::ffmpeg::blad_uruchomienia(&e))?;
        let mut wejscie = ffmpeg.stdin.take().ok_or("brak wejścia ffmpeg")?;
        let wyslano = self.wideo.iter().try_for_each(|p| wejscie.write_all(&p.dane));
        drop(wejscie);
        let status = ffmpeg.wait().map_err(|e| e.to_string())?;
        wyslano.map_err(|e| format!("Błąd przesyłania do ffmpeg: {e}"))?;
        if status.success() { Ok(()) } else { Err(format!("ffmpeg zakończył się błędem: {status}")) }
    }
}

/// Miejsce na spis treści MP4 na początku pliku: ok. 10 bajtów na pakiet (rozmiar, położenie,
/// klatki kluczowe), z ponad dwukrotnym zapasem. Za mało = ffmpeg kończy się błędem i plik składa
/// się zwykłym sposobem. Nadmiar to pusta przestrzeń w pliku (przy minutowym klipie ok. 0,3 MB).
fn zapas_spisu(pakietow: u64) -> u64 {
    pakietow * 24 + 64 * 1024
}

/// Odcinki obrazu bez przerw: (czas pierwszej klatki, czas tuż po ostatniej, numer pierwszej klatki w pliku).
/// Przerwa = odstęp między kolejnymi klatkami większy niż półtorej klatki.
fn odcinki(czasy: &[i64], okres: i64) -> Vec<(i64, i64, i64)> {
    let mut wynik: Vec<(i64, i64, i64)> = Vec::new();
    for (i, &t) in czasy.iter().enumerate() {
        match wynik.last_mut() {
            Some(o) if t - (o.1 - okres) <= okres * 3 / 2 => o.1 = t + okres,
            _ => wynik.push((t, t + okres, i as i64)),
        }
    }
    wynik
}

fn przerwy_w_obrazie(czasy: &[i64], okres: i64) -> usize {
    odcinki(czasy, okres).len().saturating_sub(1)
}

/// Długość ramki AAC (1024 próbki) w 100 ns, z częstotliwości zapisanej w nagłówku ADTS.
fn dlugosc_ramki_aac(p: &Pakiet) -> i64 {
    const CZESTOTLIWOSCI: [i64; 13] = [96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350];
    let indeks = p.dane.get(2).map(|b| ((b >> 2) & 0x0F) as usize).unwrap_or(3);
    1024 * 10_000_000 / CZESTOTLIWOSCI.get(indeks).copied().unwrap_or(48000)
}

/// Ramki dźwięku pasujące do obrazu zapisanego bez przerw i przesunięcie pierwszej z nich względem
/// pierwszej klatki (100 ns). Ramka z czasem t trafia w pliku na pozycję obrazu z tej samej chwili;
/// ramki z przerw w obrazie odpadają, a gdy dźwięk po przerwie wyprzedzałby obraz o ponad pół ramki,
/// pomijamy nadmiarowe ramki (dźwięk w pliku leci ramka po ramce, bez własnych znaczników czasu).
fn dzwiek_do_obrazu<'a>(czasy: &[i64], okres: i64, audio: Vec<&'a Pakiet>, ramka: i64) -> (i64, Vec<&'a Pakiet>) {
    let odc = odcinki(czasy, okres);
    let mut wynik = Vec::new();
    let (mut przesuniecie, mut pozycja) = (0, 0);
    let mut o = 0;
    for p in audio {
        while o < odc.len() && p.czas >= odc[o].1 {
            o += 1;
        }
        let Some(&(od, _, nr)) = odc.get(o) else { break };
        if p.czas < od {
            continue;
        }
        let cel = nr * okres + (p.czas - od);
        if wynik.is_empty() {
            przesuniecie = cel;
            pozycja = cel;
        } else if cel < pozycja - ramka / 2 {
            continue;
        }
        wynik.push(p);
        pozycja += ramka;
    }
    (przesuniecie, wynik)
}

/// Tyle ramek miks na żywo może być krótszy od najdłuższej ścieżki (koniec klipu: enkoder miksu jest
/// o kilka ramek za ścieżkami) — ok. 0,25 s.
const MIKS_KROTSZY_NAJWYZEJ: usize = 12;

/// Czy miks na żywo (`ramki` z `dzwiek_do_obrazu`, przesunięcie `przesuniecie`) nadaje się do klipu:
/// zaczyna się razem z najwcześniejszą ścieżką (co do ramki), jest prawie tak długi jak najdłuższa
/// i nie ma dziur — w pliku ramki lecą jedna po drugiej, więc dziura przesunęłaby dalszy dźwięk.
fn miks_pasuje(
    czasy: &[i64],
    okres: i64,
    ramki: &[&Pakiet],
    przesuniecie: i64,
    ramka: i64,
    najwczesniej: i64,
    najdluzej: usize,
) -> bool {
    if ramki.is_empty() || (przesuniecie - najwczesniej).abs() > ramka || ramki.len() + MIKS_KROTSZY_NAJWYZEJ < najdluzej {
        return false;
    }
    // Pozycja każdej ramki w pliku (przesunięcie + i ramek) ma się zgadzać z jej czasem w obrazie
    let odc = odcinki(czasy, okres);
    let mut o = 0;
    ramki.iter().enumerate().all(|(i, p)| {
        while o + 1 < odc.len() && p.czas >= odc[o].1 {
            o += 1;
        }
        let (od, _, nr) = odc[o];
        let cel = nr * okres + (p.czas - od);
        (cel - (przesuniecie + i as i64 * ramka)).abs() <= ramka / 2
    })
}

/// Ścieżki dźwięku pliku wynikowego. Wejścia ffmpeg nr 1.. to kolejne ścieżki z `nazwy` (0 = obraz).
/// Nazwa pierwszej ścieżki pliku z kilkoma ścieżkami dźwięku: wszystkie zmiksowane (tę słychać
/// w zwykłym odtwarzaczu i na Discordzie).
pub fn tytul_miksu(nazwy: &[&str]) -> &'static str {
    if nazwy.len() > 2 { "Wszystko razem" } else { "Gra + mikrofon" }
}

/// Jedna ścieżka jest kopiowana; przy kilku plik dostaje miks (pierwsza — odtwarzacze zwykle grają
/// tylko ją) i wszystkie oryginalne bez ponownego kodowania (do zmiany głośności w edytorze).
/// `miks` = numer wejścia z gotowym miksem (szybki zapis klipu); bez niego miks liczy filtr amix.
pub fn mapuj_dzwiek(cmd: &mut std::process::Command, nazwy: &[&str], miks: Option<usize>) {
    match nazwy.len() {
        0 => {}
        1 => {
            cmd.args(["-map", "1:a", "-c:a", "copy"]);
        }
        n => {
            if let Some(m) = miks {
                cmd.args(["-map", &format!("{m}:a"), "-c:a:0", "copy"]);
            } else {
                let wejscia: String = (1..=n).map(|i| format!("[{i}:a]")).collect();
                cmd.args(["-filter_complex", &format!("{wejscia}amix=inputs={n}:duration=longest:normalize=0[a]")])
                    .args(["-map", "[a]", "-c:a:0", "aac", "-b:a:0", "160k"]);
            }
            cmd
                .args(["-metadata:s:a:0".to_string(), format!("title={}", tytul_miksu(nazwy))])
                .args(["-metadata:s:a:0".to_string(), format!("handler_name={}", tytul_miksu(nazwy))])
                .args(["-disposition:a:0", "default"]);
            for (i, nazwa) in nazwy.iter().enumerate() {
                let wyj = i + 1;
                cmd.args(["-map", &format!("{}:a", i + 1), &format!("-c:a:{wyj}"), "copy"])
                    .args([format!("-metadata:s:a:{wyj}"), format!("title={nazwa}")])
                    // MP4 trzyma nazwę ścieżki w handler_name
                    .args([format!("-metadata:s:a:{wyj}"), format!("handler_name={nazwa}")])
                    .args([format!("-disposition:a:{wyj}"), "0".to_string()]);
            }
        }
    }
}

/// Wolne miejsce (bajty) na dysku z danym folderem, dostępne dla bieżącego użytkownika.
pub fn wolne_miejsce(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let szeroka: Vec<u16> = folder.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut wolne = 0u64;
    unsafe {
        windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            windows::core::PCWSTR(szeroka.as_ptr()),
            Some(&mut wolne),
            None,
            None,
        )
        .ok()?;
    }
    Some(wolne)
}

/// Błąd z jasnym opisem, gdy na dysku jest mniej niż `potrzeba` bajtów (nieznane = próbujemy zapisać).
pub fn sprawdz_miejsce(folder: &Path, potrzeba: u64) -> Result<(), String> {
    match wolne_miejsce(folder) {
        Some(w) if w < potrzeba => Err(format!(
            "Za mało miejsca na dysku: wolne {:.1} GB, potrzeba ok. {:.1} GB. Zwolnij miejsce albo wybierz inny folder klipów",
            w as f64 / 1e9,
            potrzeba as f64 / 1e9
        )),
        _ => Ok(()),
    }
}

/// Lokalna data i godzina w formacie 2026-11-08_17-45-03.
pub fn znacznik_czasu() -> String {
    let t = crate::system::teraz();
    format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", t.rok, t.miesiac, t.dzien, t.godzina, t.minuta, t.sekunda)
}

/// Nazwa podfolderu miesiąca („2026-11”) ze znacznika czasu.
pub fn miesiac(znacznik: &str) -> &str {
    &znacznik[..7.min(znacznik.len())]
}

/// Wolna nazwa pliku z datą (np. Clipeon_2026-11-10_18-30-00.mp4, z pulpitu Clipeon_Pulpit_…);
/// drugi zapis w tej samej sekundzie dostaje sufiks, żeby nie nadpisać klipu.
pub fn nowa_nazwa(folder: &Path, przedrostek: &str, znacznik: &str) -> PathBuf {
    let baza = format!("{przedrostek}_{znacznik}");
    let mut plik = folder.join(format!("{baza}.mp4"));
    let mut i = 2;
    while plik.exists() || plik.with_extension("mp4.tmp").exists() {
        plik = folder.join(format!("{baza}_{i}.mp4"));
        i += 1;
    }
    plik
}

#[cfg(test)]
mod testy {
    use super::{Pakiet, dlugosc_ramki_aac, dzwiek_do_obrazu, mapuj_dzwiek, miesiac, miks_pasuje, przerwy_w_obrazie, tytul_miksu, zapas_spisu};

    fn argumenty(nazwy: &[&str]) -> String {
        argumenty_z_miksem(nazwy, None)
    }

    fn argumenty_z_miksem(nazwy: &[&str], miks: Option<usize>) -> String {
        let mut cmd = std::process::Command::new("ffmpeg");
        mapuj_dzwiek(&mut cmd, nazwy, miks);
        cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn sciezki_dzwieku_w_klipie() {
        assert_eq!(argumenty(&[]), "");
        // Jedna ścieżka: kopia bez kodowania
        assert_eq!(argumenty(&["Gra"]), "-map 1:a -c:a copy");
        // Dwie: miks „Gra + mikrofon” na początku i obie oryginały
        let dwie = argumenty(&["Gra", "Mikrofon"]);
        assert!(dwie.contains("[1:a][2:a]amix=inputs=2"), "{dwie}");
        assert!(dwie.contains("title=Gra + mikrofon") && dwie.contains("-c:a:1 copy") && dwie.contains("-c:a:2 copy"), "{dwie}");
        // Trzy (gra osobno od Discorda): miks wszystkich i każda ścieżka po kolei, z nazwą
        let trzy = argumenty(&["Gra", "Discord i reszta", "Mikrofon"]);
        assert!(trzy.contains("[1:a][2:a][3:a]amix=inputs=3"), "{trzy}");
        assert!(trzy.contains("title=Wszystko razem"), "{trzy}");
        for (i, n) in ["Gra", "Discord i reszta", "Mikrofon"].iter().enumerate() {
            let wyj = i + 1;
            assert!(trzy.contains(&format!("-map {wyj}:a -c:a:{wyj} copy -metadata:s:a:{wyj} title={n}")), "{trzy}");
        }
        assert_eq!(tytul_miksu(&["Gra", "Mikrofon"]), "Gra + mikrofon");
    }

    #[test]
    fn gotowy_miks_jest_kopiowany_bez_filtra() {
        // Miks zrobiony równolegle przychodzi jako wejście 4: bez amix, ta sama kolejność i nazwy ścieżek
        let trzy = argumenty_z_miksem(&["Gra", "Discord i reszta", "Mikrofon"], Some(4));
        assert!(!trzy.contains("amix"), "{trzy}");
        assert!(trzy.starts_with("-map 4:a -c:a:0 copy"), "{trzy}");
        assert!(trzy.contains("title=Wszystko razem"), "{trzy}");
        assert!(trzy.contains("-map 3:a -c:a:3 copy -metadata:s:a:3 title=Mikrofon"), "{trzy}");
    }

    #[test]
    fn zapas_na_spis_rosnie_z_dlugoscia_klipu() {
        // 60 s: 3600 klatek + 3 ścieżki po ~2800 ramek ≈ 12 000 pakietów → spis ~126 KB musi się zmieścić
        assert!(zapas_spisu(12_000) > 126 * 1024);
        assert!(zapas_spisu(0) >= 64 * 1024);
    }

    fn pakiet(czas: i64) -> Pakiet {
        Pakiet { czas, klucz: true, dane: std::sync::Arc::from(vec![0xFFu8, 0xF1, 0x4C, 0x80]) }
    }

    #[test]
    fn ramka_aac_48_khz() {
        // Indeks częstotliwości 3 (48 kHz) w trzecim bajcie nagłówka ADTS
        assert_eq!(dlugosc_ramki_aac(&pakiet(0)), 1024 * 10_000_000 / 48000);
    }

    #[test]
    fn dzwiek_bez_przerw_w_obrazie_zostaje_caly() {
        let okres = 333_333;
        let czasy: Vec<i64> = (0..90).map(|i| 1_000_000 + i * okres).collect();
        let ramka = 213_333;
        let audio: Vec<Pakiet> = (0..140).map(|i| pakiet(1_050_000 + i * ramka)).collect();
        let (przes, ramki) = dzwiek_do_obrazu(&czasy, okres, audio.iter().collect(), ramka);
        assert_eq!(przes, 50_000);
        // Ramki od pierwszej klatki do końca ostatniej (90 klatek = 3 s ≈ 140 ramek)
        assert_eq!(ramki.len(), audio.iter().filter(|p| p.czas < 1_000_000 + 90 * okres).count());
        assert_eq!(przerwy_w_obrazie(&czasy, okres), 0);
    }

    #[test]
    fn dzwiek_z_przerwy_w_obrazie_odpada() {
        let okres = 333_333;
        // 30 klatek, 2 s przerwy (restart nagrywania), znów 30 klatek
        let mut czasy: Vec<i64> = (0..30).map(|i| i * okres).collect();
        let po = 30 * okres + 20_000_000;
        czasy.extend((0..30).map(|i| po + i * okres));
        assert_eq!(przerwy_w_obrazie(&czasy, okres), 1);
        let ramka = 213_333;
        let audio: Vec<Pakiet> = (0..((po + 30 * okres) / ramka)).map(|i| pakiet(i * ramka)).collect();
        let (przes, ramki) = dzwiek_do_obrazu(&czasy, okres, audio.iter().collect(), ramka);
        assert_eq!(przes, 0);
        // Żadna ramka z przerwy
        assert!(ramki.iter().all(|p| p.czas < 30 * okres || p.czas >= po));
        // Dźwięk trwa tyle, co obraz w pliku (60 klatek = 2 s), z dokładnością do ramki
        let dlugosc = ramki.len() as i64 * ramka;
        assert!((dlugosc - 60 * okres).abs() <= 2 * ramka, "{dlugosc}");
        // Pierwsza ramka po przerwie ląduje w pliku przy 30. klatce
        let k = ramki.iter().position(|p| p.czas >= po).unwrap() as i64;
        assert!((k * ramka - 30 * okres).abs() <= ramka);
    }

    #[test]
    fn miks_na_zywo_tylko_gdy_pokrywa_caly_klip() {
        // 2 s obrazu 30 kl./s, ramki AAC po 1024 próbki przy 48 kHz
        let okres = 10_000_000 / 30;
        let czasy: Vec<i64> = (0..60).map(|i| 1_000_000 + i * okres).collect();
        let ramka = 1024 * 10_000_000 / 48_000;
        let ramki_od = |start: i64, ile: i64| -> Vec<Pakiet> { (0..ile).map(|k| pakiet(start + k * ramka)).collect() };
        let sprawdz = |m: &[Pakiet], najwczesniej: i64, najdluzej: usize| {
            let (przesuniecie, r) = dzwiek_do_obrazu(&czasy, okres, m.iter().collect(), ramka);
            miks_pasuje(&czasy, okres, &r, przesuniecie, ramka, najwczesniej, najdluzej)
        };
        let caly = ramki_od(1_000_000, 90);
        assert!(sprawdz(&caly, 0, 90));
        // Kilka ramek krócej na końcu: dalej dobrze
        assert!(sprawdz(&caly[..85], 0, 90));
        // Zaczyna się sekundę za ścieżkami albo jest o sekundę krótszy: nie
        assert!(!sprawdz(&ramki_od(11_000_000, 43), 0, 90));
        assert!(!sprawdz(&caly[..45], 0, 90));
        // Dziura w środku (miks ruszył od nowa): nie
        let mut z_dziura = ramki_od(1_000_000, 40);
        z_dziura.extend(ramki_od(1_000_000 + 45 * ramka, 45));
        assert!(!sprawdz(&z_dziura, 0, 85));
        assert!(!sprawdz(&[], 0, 1));
    }

    #[test]
    fn podfolder_miesiaca_ze_znacznika() {
        assert_eq!(miesiac("2026-11-10_18-30-00"), "2026-11");
        assert_eq!(miesiac("2027-01-01_00-00-00"), "2027-01");
    }
}
