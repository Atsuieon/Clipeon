// macOS: globalne skróty klawiszowe. Etap 0 wersji na Maca — skróty są sprawdzane (ustawienia), ale
// jeszcze nie działają; przyjdą razem z nagrywaniem. Alt = Option (⌥).

/// Modyfikatory w postaci liczby (ten sam kształt co na Windows, żeby config.rs był wspólny).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Modyfikatory(pub u32);

const ALT: u32 = 1;
const CTRL: u32 = 2;
const SHIFT: u32 = 4;
const CMD: u32 = 8;

/// Rozbiera skrót „Alt+F10” na modyfikatory i kod klawisza.
pub fn parsuj(skrot: &str) -> Result<(Modyfikatory, u32), String> {
    let mut modyfikatory = 0;
    let mut klawisz = None;
    for czesc in skrot.split('+').map(|c| c.trim().to_ascii_uppercase()) {
        match czesc.as_str() {
            "ALT" | "OPTION" => modyfikatory |= ALT,
            "CTRL" | "CONTROL" => modyfikatory |= CTRL,
            "SHIFT" => modyfikatory |= SHIFT,
            "WIN" | "CMD" | "COMMAND" => modyfikatory |= CMD,
            k => {
                let kod = match k.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()) {
                    Some(n @ 1..=24) => 0x70 + n - 1,
                    _ if k.len() == 1 && k.chars().all(|c| c.is_ascii_alphanumeric()) => k.as_bytes()[0] as u32,
                    _ => return Err(format!("Nieznany klawisz \"{k}\" w skrócie \"{skrot}\"")),
                };
                if klawisz.replace(kod).is_some() {
                    return Err(format!("Skrót \"{skrot}\" ma więcej niż jeden zwykły klawisz"));
                }
            }
        }
    }
    Ok((Modyfikatory(modyfikatory), klawisz.ok_or(format!("Skrót \"{skrot}\" nie ma zwykłego klawisza"))?))
}

/// Działający nasłuch skrótu; zniszczenie go zwalnia skrót.
pub struct Nasluch;

impl Drop for Nasluch {
    // Tu skrót zostanie zwolniony, gdy skróty na macOS zaczną działać
    fn drop(&mut self) {}
}

pub fn nasluchuj(
    skrot: &str,
    _akcja: impl Fn() + Send + 'static,
    _zglos: impl Fn(Option<String>) + Send + 'static,
) -> Result<Nasluch, String> {
    parsuj(skrot)?;
    Err("Skróty klawiszowe na macOS będą w następnej wersji".into())
}
