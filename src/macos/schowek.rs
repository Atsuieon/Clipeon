// macOS: plik do schowka (Cmd+V w Discordzie albo Finderze). Przez AppleScript, bez dodatkowych bibliotek.
use std::path::Path;

pub fn kopiuj_plik(plik: &Path) -> Result<(), String> {
    let sciezka = plik.to_str().ok_or("Ścieżka klipu ma nieobsługiwane znaki")?.replace('\\', "\\\\").replace('"', "\\\"");
    let wynik = std::process::Command::new("osascript")
        .args(["-e", &format!("set the clipboard to (POSIX file \"{sciezka}\")")])
        .output()
        .map_err(|e| format!("Nie udało się skopiować klipu: {e}"))?;
    if wynik.status.success() {
        Ok(())
    } else {
        Err(format!("Nie udało się skopiować klipu: {}", String::from_utf8_lossy(&wynik.stderr).trim()))
    }
}
