# latest.json dla automatycznych aktualizacji Tauri (Windows + Mac, gdy jest). Użycie:
#   python3 instalator/latest.py <folder z plikami wydania> <właściciel/repozytorium>
import datetime
import json
import pathlib
import re
import sys

folder = pathlib.Path(sys.argv[1])
repo = sys.argv[2]
wersja = re.search(r'^version = "(.+)"', pathlib.Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)


def wpis(plik):
    podpis = (folder / (plik.name + ".sig")).read_text(encoding="utf-8-sig").strip()
    return {"signature": podpis, "url": f"https://github.com/{repo}/releases/download/v{wersja}/{plik.name}"}


platformy = {}
for instalator in folder.glob("*-setup.exe"):
    platformy["windows-x86_64"] = platformy["windows-x86_64-nsis"] = wpis(instalator)
for paczka in folder.glob("*.app.tar.gz"):
    # Jedna aplikacja dla obu procesorów (universal)
    for p in ("darwin-aarch64", "darwin-x86_64", "darwin-aarch64-app", "darwin-x86_64-app"):
        platformy[p] = wpis(paczka)
if "windows-x86_64" not in platformy:
    sys.exit("Brak instalatora dla Windows")

print(json.dumps({
    "version": wersja,
    "notes": f"Clipeon {wersja}",
    "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "platforms": platformy,
}, indent=2, ensure_ascii=False))
