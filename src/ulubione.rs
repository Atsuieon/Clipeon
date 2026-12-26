// Ulubione klipy (gwiazdka w bibliotece): nazwy plików w %APPDATA%\Clipeon\ulubione.json.
// Sama nazwa wystarcza — ma w sobie datę i godzinę nagrania (zastąpienie klipu wersją z edytora
// zostawia tę samą nazwę, a „Zmień nazwę” przenosi gwiazdkę na nową).
use crate::Zablokuj;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Wczytane ulubione (None = jeszcze nie czytano pliku).
static ULUBIONE: std::sync::Mutex<Option<BTreeSet<String>>> = std::sync::Mutex::new(None);

fn plik() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Clipeon").join("ulubione.json"))
}

fn wczytaj(plik: Option<&Path>) -> BTreeSet<String> {
    plik.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn zapisz(plik: &Path, zestaw: &BTreeSet<String>) -> Result<(), String> {
    if let Some(folder) = plik.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("Nie mogę utworzyć {}: {e}", folder.display()))?;
    }
    let tekst = serde_json::to_string_pretty(zestaw).map_err(|e| e.to_string())?;
    std::fs::write(plik, tekst).map_err(|e| format!("Nie udało się zapisać ulubionych: {e}"))
}

/// Nazwy plików ulubionych klipów.
pub fn wszystkie() -> BTreeSet<String> {
    ULUBIONE.zablokuj().get_or_insert_with(|| wczytaj(plik().as_deref())).clone()
}

/// Dodaje klip do ulubionych albo go z nich zdejmuje (zapis od razu na dysk).
pub fn ustaw(klip: &Path, ulubiony: bool) -> Result<(), String> {
    let plik = plik().ok_or("Brak zmiennej APPDATA")?;
    let mut pamiec = ULUBIONE.zablokuj();
    let zestaw = pamiec.get_or_insert_with(|| wczytaj(Some(&plik)));
    let nowy = zmien(zestaw, klip, ulubiony)?;
    if nowy != *zestaw {
        zapisz(&plik, &nowy)?;
        *zestaw = nowy;
    }
    Ok(())
}

/// Gwiazdka idzie za klipem po zmianie nazwy pliku.
pub fn przenies(stara: &str, nowa: &str) -> Result<(), String> {
    let plik = plik().ok_or("Brak zmiennej APPDATA")?;
    let mut pamiec = ULUBIONE.zablokuj();
    let zestaw = pamiec.get_or_insert_with(|| wczytaj(Some(&plik)));
    if !zestaw.contains(stara) {
        return Ok(());
    }
    let mut nowy = zestaw.clone();
    nowy.remove(stara);
    nowy.insert(nowa.to_string());
    zapisz(&plik, &nowy)?;
    *zestaw = nowy;
    Ok(())
}

/// Zestaw po zmianie jednego klipu (pierwotny zostaje, dopóki zapis na dysk się nie uda).
fn zmien(zestaw: &BTreeSet<String>, klip: &Path, ulubiony: bool) -> Result<BTreeSet<String>, String> {
    let nazwa = klip.file_name().ok_or("To nie jest plik klipu")?.to_string_lossy().into_owned();
    let mut nowy = zestaw.clone();
    if ulubiony {
        nowy.insert(nazwa);
    } else {
        nowy.remove(&nazwa);
    }
    Ok(nowy)
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn gwiazdka_przetrwa_zapis_i_odczyt() {
        let plik = std::env::temp_dir().join(format!("clipeon-test-ulubione-{}", std::process::id())).join("ulubione.json");
        let klip = Path::new("C:/Klipy/2026-12/Clipeon_2026-12-12_03-00-00.mp4");
        let z = zmien(&BTreeSet::new(), klip, true).unwrap();
        assert!(z.contains("Clipeon_2026-12-12_03-00-00.mp4"));
        zapisz(&plik, &z).unwrap();
        assert_eq!(wczytaj(Some(&plik)), z);
        // Zdjęcie gwiazdki, a brak pliku albo zepsuty plik = brak ulubionych
        assert!(zmien(&z, klip, false).unwrap().is_empty());
        std::fs::write(&plik, "{zepsute").unwrap();
        assert!(wczytaj(Some(&plik)).is_empty());
        assert!(wczytaj(None).is_empty());
        let _ = std::fs::remove_dir_all(plik.parent().unwrap());
    }
}
