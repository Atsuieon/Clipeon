// Test okna Clipeona bez Windowsa: otwiera ui/index.html w Chromium z udawanym Tauri
// i sprawdza, że skrypt startuje bez błędów, a najważniejsze elementy działają.
// Uruchomienie: npm install --no-save playwright && npx playwright install chromium && node testy/okno.mjs
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const ui = fileURLToPath(new URL("../ui/", import.meta.url));
const bledy = [];
// ZRZUTY=folder zapisuje zrzuty okna do obejrzenia (np. ZRZUTY=/tmp node testy/okno.mjs)
const zrzut = async (nazwa) => process.env.ZRZUTY && strona.screenshot({ path: `${process.env.ZRZUTY}/${nazwa}.png`, fullPage: true });
const sprawdz = (warunek, opis) => {
  if (!warunek) {
    bledy.push(opis);
    if (process.env.NA_BIEZACO) console.log("✗", opis);
  }
};

// 1. Każdy $("id") z app.js istnieje w index.html (tak zepsuło się okno w 1.3.2)
const js = readFileSync(ui + "app.js", "utf8");
const html = readFileSync(ui + "index.html", "utf8");
for (const id of new Set([...js.matchAll(/\$\("([\w-]+)"\)/g)].map((m) => m[1]))) {
  sprawdz(html.includes(`id="${id}"`), `app.js odwołuje się do #${id}, którego nie ma w index.html`);
}

// Każde id w index.html jest jedno (1.5.6: drugi #cofnij-zmiany w edytorze zepsuł przycisk w Ustawieniach)
const ileId = new Map();
for (const m of html.matchAll(/\sid="([\w-]+)"/g)) ileId.set(m[1], (ileId.get(m[1]) || 0) + 1);
for (const [id, n] of ileId) sprawdz(n === 1, `id="${id}" jest w index.html ${n} razy`);

// Podgląd głośności na żywo gra ścieżki z adresów blob: — polityka bezpieczeństwa okna musi je wpuszczać
const csp = JSON.parse(readFileSync(new URL("../tauri.conf.json", import.meta.url), "utf8")).app.security.csp;
sprawdz(/media-src[^;]*\bblob:/.test(csp), "CSP w tauri.conf.json nie wpuszcza blob: w media-src (dźwięk na żywo w edytorze byłby zablokowany)");

// 2. Okno w przeglądarce z udawanym rdzeniem
function udawanyTauri() {
  const cfg = {
    bufor_sekundy: 30, fps: 60, bitrate_mbps: 20, enkoder: "auto", dzwiek_systemowy: true, mikrofon: false,
    folder_klipow: "C:\\Klipy", skrot: "Alt+F10", ikona_przy_zegarze: true, ikona_ustawiona: true,
    dzwiek_zapisu: true, powiadomienie_zapisu: true, podpis_w_pliku: true, sprzatanie_dni: 0, sprzatanie_gb: 0,
    sprawdzaj_aktualizacje: true, monitor: "", monitor_id: "", tryb: "gra", monitor_pulpitu: "",
    monitor_pulpitu_id: "", fps_pulpitu: 30, bitrate_pulpitu_mbps: 12, metoda_przechwytywania: "auto",
    mikrofon_urzadzenie: "", gra: "", gra_nazwa: "", skrot_filmu: "Alt+F9", animowane_tlo: true, kolorowy_napis: true,
    format_filmu: "bez_zmian", skrot_znacznika: "Alt+F8", jezyk: "pl", tylko_gra: false, glos: false, glos_czulosc: 2,
  };
  const stan = {
    nagrywa: true, pauza: false, bledy: [], wznawianie: null, przelaczanie: null, tryb: "gra", ekran: "Ekran 1", monitor: "",
    droga: "dda", gra: "Gra testowa", wybrana_gra: "", gra_proces: "", czeka_na_gre: false, mikrofon: true,
    ramka: false, film: null, film_zapis: false, skrot_filmu_blad: null, film_zmniejszanie: null,
  };
  const odpowiedzi = {
    stan: () => stan,
    // Błędy okna (jezyk.js wysyła je do dziennika rdzenia) — test wymaga, żeby ich nie było
    blad_okna: (a) => {
      (window.__bledyOkna ||= []).push(a.opis);
    },
    // Język z „zapisanych ustawień” (przetrwa przeładowanie strony, jak config w rdzeniu)
    // __wolneUstawienia (ms): jak Clipeon tuż po starcie, gdy wykrywanie enkoderów jeszcze trwa
    ustawienia: async () => (window.__wolneUstawienia && (await new Promise((r) => setTimeout(r, window.__wolneUstawienia))), odpowiedzi.ustawieniaTeraz()),
    ustawieniaTeraz: () => ({ cfg: { ...structuredClone(cfg), jezyk: (() => {
      try {
        return sessionStorage.getItem("test.jezyk") || cfg.jezyk;
      } catch {
        return cfg.jezyk;
      }
    })() }, autostart: false, enkodery: [["auto", "Automatycznie"]], formaty_filmu: [["bez_zmian", "Pełna jakość — bez zmian (największy plik)"], ["hevc", "Mniejszy plik — HEVC, ok. połowa rozmiaru"], ["av1", "Najmniejszy plik — AV1, ok. 1/3 rozmiaru"]], wersja: "test", repozytorium: "" }),
    mikrofony: () => [
      { id: "m1", nazwa: "Mikrofon (USB)", domyslny: true },
      { id: "m2", nazwa: "Mikrofon (Zestaw)", domyslny: false },
    ],
    gry: () => [{ nazwa: "Gra testowa", proces: "gra.exe" }, { nazwa: "Druga gra", proces: "druga.exe" }],
    monitory: () => [{ id: "\\\\.\\DISPLAY1", numer: 1, glowny: true, nazwa: "Monitor", opis: "Ekran 1", szerokosc: 1920, wysokosc: 1080, hz: 144, hdr: false }],
    klipy: () => window.__klipy || [],
    klip_do_otwarcia: () => {
      const k = window.__klipZDymka || null;
      window.__klipZDymka = null;
      return k;
    },
    miniatura: (a) => window.__miniatury?.[a.sciezka] || null,
    ikona_programu: (a) => window.__ikony?.[a.nazwa] || null,
    przelacz_film: () => {
      window.__filmy = (window.__filmy || 0) + 1;
    },
    wstrzymaj_skroty: (a) => {
      window.__wstrzymania = [...(window.__wstrzymania || []), a.wstrzymaj];
    },
    zapisz_ustawienia: (a) => {
      window.__zapisane = a;
      try {
        sessionStorage.setItem("test.jezyk", a.cfg.jezyk);
      } catch {}
    },
    info_klipu: () => ({ dlugosc: 20, sciezki_audio: 3, fps: 60, szerokosc: 192, wysokosc: 108, webp: true, ...window.__info }),
    kopiuj_klip: (a) => {
      window.__skopiowane = a.sciezka;
    },
    dzwiek_podgladu: () => {
      const b = atob(window.__dzwiek);
      const u = new Uint8Array(b.length);
      for (let i = 0; i < b.length; i++) u[i] = b.charCodeAt(i);
      return u.buffer;
    },
    // Wykres głośności: cisza, potem coraz głośniej
    fala_dzwieku: (a) => Array.from({ length: a.kubelki }, (_, i) => (i < a.kubelki / 4 ? 0 : Math.round((i / a.kubelki) * 255))),
    eksportuj: (a) => {
      window.__zlecenia = [...(window.__zlecenia || []), a.zlecenie];
      const animacja = ["gif", "webp"].includes(a.zlecenie.format);
      return { sciezka: animacja ? `C:\\Klipy\\klip_cut.${a.zlecenie.format}` : a.sciezka, rozmiar: 1234567 };
    },
    // Nauka komendy głosowej: każde wywołanie to jedno powiedzenie frazy
    glos_probka: (a) => {
      window.__probkiGlosu = a.odNowa ? 1 : (window.__probkiGlosu || 0) + 1;
      return { zebrane: window.__probkiGlosu, gotowe: window.__probkiGlosu === 3 };
    },
    glos_usun: () => {
      window.__glosUsuniety = true;
    },
    zmienia_nagrywanie: () => !!window.__restart,
    zapisz_klip: () => {
      window.__klipyZeSkrotu = (window.__klipyZeSkrotu || 0) + 1;
    },
    ustaw_ulubiony: (a) => {
      window.__ulubione = [...(window.__ulubione || []), a];
    },
    usun_klip: (a) => {
      window.__usuniete = [...(window.__usuniete || []), a.sciezka];
    },
    zmien_nazwe_klipu: (a) => {
      const k = (window.__klipy || []).find((k) => k.sciezka === a.sciezka);
      const nowa = a.sciezka.replace(/[^\\]+$/, `${a.nazwa}.mp4`);
      if (k) Object.assign(k, { sciezka: nowa, nazwa: `${a.nazwa}.mp4`, wlasna: a.nazwa });
      return nowa;
    },
    otworz_wsparcie: () => {
      window.__wsparcie = (window.__wsparcie || 0) + 1;
    },
    ustaw_gre: (a) => {
      stan.gra_proces = a.proces;
      stan.wybrana_gra = a.nazwa;
      window.__wybranaGra = a;
    },
  };
  // Tauri podmienia confirm() na asynchroniczne okno systemowe: zwraca obietnicę, a nie true/false
  window.confirm = async (tekst) => {
    window.__pytania = [...(window.__pytania || []), tekst];
    return !!window.__odpowiedz;
  };
  window.__TAURI__ = {
    core: { invoke: async (k, a) => (odpowiedzi[k] ? odpowiedzi[k](a) : null), convertFileSrc: (x) => (/^[A-Z]:\\/.test(x) ? `data:video/mp4;base64,` : x) },
    event: { listen: async () => () => {} },
    window: {
      getCurrentWindow: () => ({
        minimize() {}, toggleMaximize() {}, close() {}, isMaximized: async () => false, onResized() {},
        // Zamknięcie okna: test woła zapamiętaną obsługę sam, tak jak Tauri przy krzyżyku albo Alt+F4
        onCloseRequested(h) { window.__przyZamknieciu = h; },
        destroy() { window.__zniszczone = (window.__zniszczone || 0) + 1; },
      }),
    },
  };
}

// Zwykłe paski przewijania jak w oknie Windows (bez tej flagi Chromium bez okna ma niewidoczne paski o zerowej szerokości)
const przegladarka = await chromium.launch({ ignoreDefaultArgs: ["--hide-scrollbars"] });
const strona = await przegladarka.newPage({ viewport: { width: 1200, height: 800 } });
strona.on("pageerror", (e) => bledy.push(`błąd skryptu: ${e.message}`));
strona.on("console", (m) => m.type() === "error" && bledy.push(`konsola: ${m.text()}`));
await strona.addInitScript(udawanyTauri);
await strona.addInitScript((d) => (window.__dzwiek = d), readFileSync(new URL("dzwiek.webm", import.meta.url)).toString("base64"));
await strona.goto(pathToFileURL(ui + "index.html").href);
await strona.waitForTimeout(500);

sprawdz((await strona.textContent("#status-tekst")) !== "Łączenie…", "status został na „Łączenie…”");
for (const id of ["okno-min", "okno-max", "okno-zamknij"]) {
  sprawdz((await strona.locator(`#${id} svg`).count()) === 1, `przycisk #${id} nie ma ikony`);
}

// Różne stany rdzenia nie mogą wywrócić okna
for (const zmiana of [
  { pauza: true, nagrywa: false },
  { czeka_na_gre: true, nagrywa: false, wybrana_gra: "Gra <b>testowa</b>", gra_proces: "gra.exe" },
  { bledy: ["Nie udało się uruchomić nagrywania"], nagrywa: false },
  { wznawianie: "brak nowych klatek" },
  { film: 75 },
  { film: null, film_zapis: true },
  { droga: "potok", ramka: true, skrot_filmu_blad: "Skrót Alt+F9 jest zajęty przez inny program" },
  { tryb: "pulpit", ekran: "Ekran 2" },
]) {
  await strona.evaluate((z) => pokazStan({ ...stan, ...z }), zmiana);
}
sprawdz((await strona.textContent("#wybor")).includes("Ekran 2"), "w trybie pulpitu przycisk nie pokazuje ekranu");
// Przekreślony mikrofon przy statusie tylko wtedy, gdy mikrofon nie jest nagrywany
sprawdz(await strona.isHidden("#status-mik"), "ikona wyłączonego mikrofonu widoczna przy włączonym mikrofonie");
await strona.evaluate(() => pokazStan({ ...stan, mikrofon: false }));
sprawdz((await strona.isVisible("#status-mik")) && (await strona.locator("#status-mik svg").count()) === 1, "brak ikony przekreślonego mikrofonu przy wyłączonym mikrofonie");
await zrzut("0-mikrofon-wylaczony");
await strona.evaluate(() => pokazStan({ ...stan, mikrofon: true }));
// Żółty mikrofon z wyjaśnieniem, gdy mikrofon nagrywa ciszę albo zamarzł
await strona.evaluate(() => pokazStan({ ...stan, mikrofon: true, uwaga_mikrofonu: "Mikrofon od dłuższej chwili nagrywa idealną ciszę." }));
sprawdz(
  (await strona.isVisible("#status-mik.uwaga")) && (await strona.getAttribute("#status-mik", "title")).includes("ciszę"),
  "brak żółtego mikrofonu z wyjaśnieniem przy uwadze o mikrofonie",
);
await zrzut("0-mikrofon-uwaga");
await strona.evaluate(() => pokazStan({ ...stan, uwaga_mikrofonu: null }));
sprawdz(await strona.isHidden("#status-mik"), "żółty mikrofon został po zniknięciu uwagi");
await strona.evaluate(() => pokazStan({ ...stan, tryb: "gra", pauza: false, czeka_na_gre: false, bledy: [], wznawianie: null, nagrywa: true, film: null, film_zapis: false, droga: "dda", ramka: false, skrot_filmu_blad: null }));

// Czarny obraz (Windows oddaje puste klatki, 1.5.5): żółty pasek z wyjaśnieniem, nagrywanie dalej trwa
await strona.evaluate(() => pokazStan({ ...stan, uwaga_obrazu: "Od kilkudziesięciu sekund Clipeon nagrywa sam czarny obraz." }));
sprawdz(
  (await strona.isVisible("#baner")) &&
    (await strona.textContent("#baner-tytul")) === "Nagranie jest czarne" &&
    (await strona.textContent("#baner-opis")).includes("czarny obraz") &&
    (await strona.locator("#baner-kropka.wznawianie").count()) === 1,
  "brak żółtego paska przy czarnym obrazie",
);
await zrzut("0-czarny-obraz");
await strona.evaluate(() => pokazStan({ ...stan, uwaga_obrazu: null }));
sprawdz(await strona.isHidden("#baner"), "pasek o czarnym obrazie został po powrocie obrazu");

// Usuwanie klipu czeka na odpowiedź w okienku (1.5.5: bez await „Anuluj” nic nie dawało, klip szedł do Kosza)
await strona.evaluate(() => usun({ nazwa: "klip.mp4", sciezka: "C:\\Klipy\\klip.mp4" }));
await strona.waitForTimeout(100);
sprawdz((await strona.evaluate(() => (window.__pytania || []).length)) === 1, "usuwanie klipu nie pyta o potwierdzenie");
sprawdz((await strona.evaluate(() => window.__usuniete || [])).length === 0, "„Anuluj” przy usuwaniu klipu i tak przenosi go do Kosza");
await strona.evaluate(() => (window.__odpowiedz = true));
await strona.evaluate(() => usun({ nazwa: "klip.mp4", sciezka: "C:\\Klipy\\klip.mp4" }));
await strona.waitForTimeout(100);
sprawdz((await strona.evaluate(() => window.__usuniete || [])).length === 1, "„OK” przy usuwaniu klipu nie przenosi go do Kosza");
await strona.evaluate(() => (window.__odpowiedz = false));

// Windows zmienił urządzenie dźwięku (np. po zamknięciu gry): żółta kropka z napisem, bez paska z błędem
await strona.evaluate(() => pokazStan({ ...stan, przelaczanie: "dźwięk" }));
sprawdz((await strona.textContent("#status-tekst")) === "Przełączam…", "przełączanie dźwięku nie zmienia napisu przy kropce");
sprawdz((await strona.locator("#kropka.wznawianie").count()) === 1, "przełączanie dźwięku nie daje żółtej kropki");
sprawdz(await strona.isHidden("#baner"), "przełączanie dźwięku pokazuje pasek z problemem");
await zrzut("0-przelaczanie-dzwieku");
await strona.evaluate(() => pokazStan({ ...stan, przelaczanie: null }));
sprawdz((await strona.textContent("#status-tekst")) === "Nagrywa: Gra testowa · 60 kl./s", "po przełączeniu dźwięku status nie wraca do „Nagrywa”");


// ---------- Tło ze znaków i płyn pod myszką ----------
// Jasne znaki (przezroczystość ≥ 0,4) rysuje tylko smuga — liczymy je wokół podanego punktu
const jasneZnaki = (x, y) =>
  strona.evaluate(([x, y]) => {
    const c = document.getElementById("tlo");
    const s = c.width / window.innerWidth;
    const d = c.getContext("2d").getImageData((x - 80) * s, (y - 80) * s, 160 * s, 160 * s).data;
    let n = 0;
    for (let i = 3; i < d.length; i += 4) if (d[i] >= 95) n++;
    return n;
  }, [x, y]);
sprawdz(await strona.evaluate(() => {
  const c = document.getElementById("tlo");
  const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
  for (let i = 3; i < d.length; i += 4) if (d[i]) return true;
  return false;
}), "tło ze znaków jest puste");
// Tło nie zajmuje całego okna: spora część jest czarna (plamy napisu, kropki na brzegach, potem nic).
// Liczymy kwadraty 12 × 12 px, w których nie ma ani jednego znaku.
const czarne = await strona.evaluate(() => {
  const c = document.getElementById("tlo");
  const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
  const K = 12;
  let [puste, wszystkie] = [0, 0];
  for (let by = 0; by + K <= c.height; by += K) {
    for (let bx = 0; bx + K <= c.width; bx += K) {
      let jest = false;
      for (let y = by; y < by + K && !jest; y++) for (let x = bx; x < bx + K; x++) if (d[(y * c.width + x) * 4 + 3]) { jest = true; break; }
      wszystkie++;
      if (!jest) puste++;
    }
  }
  return puste / wszystkie;
});
sprawdz(czarne > 0.2, `tło jest za gęste: tylko ${(czarne * 100).toFixed(0)}% okna jest czarne`);
// Szybki ruch nad pustym miejscem zostawia smugę na całej drodze…
// Smuga gaśnie w prawdziwym czasie, a na zajętej maszynie CI ruch i pomiar trwają dłużej — początek
// zdążał zgasnąć przed pomiarem po całym ruchu. Dlatego mierzymy w trakcie ruchu (pomiar zastępuje
// krótką pauzę między krokami) i zaraz po nim, a liczy się najjaśniejszy pomiar każdego miejsca.
await strona.mouse.move(440, 640);
await strona.waitForTimeout(100);
let [poczatek, koniec] = [0, 0];
for (let i = 1; i <= 8; i++) {
  await strona.mouse.move(440 + i * 30, 640 + (i % 3) * 4);
  if (i >= 3) poczatek = Math.max(poczatek, await jasneZnaki(500, 640));
  else await strona.waitForTimeout(12);
}
for (let proba = 0; proba < 10; proba++) {
  await strona.waitForTimeout(30);
  [poczatek, koniec] = [Math.max(poczatek, await jasneZnaki(500, 640)), Math.max(koniec, await jasneZnaki(640, 640))];
}
sprawdz(poczatek > 20 && koniec > 20, `szybki ruch myszki nie zostawia smugi: ${poczatek}, ${koniec}`);
await zrzut("0a-tlo-smuga");
// …myszka, która stoi, niczego nie podtrzymuje: smuga sama gaśnie
await strona.waitForTimeout(6000);
sprawdz((await jasneZnaki(500, 640)) === 0 && (await jasneZnaki(640, 640)) === 0, "smuga nie gaśnie, gdy myszka stoi");
// Powolny ruch zostawia najwyżej maleńką plamkę (szybki — szeroką strugę)
for (let i = 1; i <= 30; i++) {
  await strona.mouse.move(440 + i * 2, 660);
  await strona.waitForTimeout(25);
}
await strona.waitForTimeout(60);
const wolno = await jasneZnaki(490, 660);
sprawdz(wolno * 4 < Math.max(poczatek, koniec), `powolny ruch myszki zostawia za dużą plamę: ${wolno} (szybki: ${poczatek}, ${koniec})`);
await strona.waitForTimeout(6000);
sprawdz((await jasneZnaki(490, 660)) === 0, "plamka po powolnym ruchu nie gaśnie");
// Nad przyciskiem smuga nie powstaje
const przyciskFolder = await strona.locator("#otworz-folder").boundingBox();
await strona.mouse.move(przyciskFolder.x + 4, przyciskFolder.y + 10);
await strona.waitForTimeout(50);
for (let i = 1; i <= 6; i++) {
  await strona.mouse.move(przyciskFolder.x + 4 + i * 12, przyciskFolder.y + 10 + (i % 2) * 6);
  await strona.waitForTimeout(12);
}
await strona.waitForTimeout(60);
sprawdz((await jasneZnaki(przyciskFolder.x + 40, przyciskFolder.y + 10)) === 0, "smuga powstaje, gdy mysz jest nad przyciskiem");
// Napis „Clipeon” z cząsteczek: przezroczysty tekst w HTML, kropki na płótnie nad nim (napis.js)
await strona.evaluate(() => window.Napis.zlot());
await strona.waitForTimeout(2200);
const kropki = () => strona.evaluate(() => {
  const p = document.querySelector(".marka-plotno");
  if (!p || p.hidden) return -1;
  const d = p.getContext("2d").getImageData(0, 0, p.width, p.height).data;
  let ile = 0;
  for (let i = 3; i < d.length; i += 4) if (d[i] > 100) ile++;
  return ile;
});
const naPlotnie = await kropki();
const tekstMarki = await strona.evaluate(() => getComputedStyle(document.querySelector(".marka")).color);
sprawdz(naPlotnie > 200 && tekstMarki === "rgba(0, 0, 0, 0)", `napis „Clipeon” bez kropek: ${naPlotnie} jasnych pikseli, kolor tekstu ${tekstMarki}`);
// Kliknięcie w napis rozpryskuje kropki: część wylatuje poza litery
const pozaLiterami = () => strona.evaluate(() => {
  const m = document.querySelector(".marka").getBoundingClientRect();
  const p = document.querySelector(".marka-plotno");
  const r = p.getBoundingClientRect();
  const s = p.width / r.width;
  const d = p.getContext("2d").getImageData(0, 0, p.width, p.height).data;
  let ile = 0;
  for (let y = 0; y < p.height; y++) for (let x = 0; x < p.width; x++) {
    const [cx, cy] = [r.left + x / s, r.top + y / s];
    if (d[(y * p.width + x) * 4 + 3] > 100 && (cx < m.left - 4 || cx > m.right + 4 || cy < m.top - 4 || cy > m.bottom + 4)) ile++;
  }
  return ile;
});
const przedKliknieciem = await pozaLiterami();
const pudloMarki = await strona.locator(".marka").boundingBox();
await strona.mouse.click(pudloMarki.x + pudloMarki.width / 2, pudloMarki.y + pudloMarki.height / 2);
await strona.mouse.move(pudloMarki.x + 600, pudloMarki.y + 300);
await strona.waitForTimeout(250);
const poKliknieciu = await pozaLiterami();
sprawdz(poKliknieciu > przedKliknieciem + 20, `kliknięcie nie rozprysnęło kropek (${przedKliknieciem} → ${poKliknieciu})`);
// Ustawienie wyłączone: zwykły biały napis, płótno schowane
await strona.evaluate(() => { cfg.kolorowy_napis = false; odswiezPrzyciskZapisu(); });
const bialy = await strona.evaluate(() => getComputedStyle(document.querySelector(".marka")).color);
sprawdz((await kropki()) === -1 && bialy !== "rgba(0, 0, 0, 0)", `wyłączony napis z cząsteczek dalej widać jako kropki (kolor tekstu ${bialy})`);
await strona.evaluate(() => { cfg.kolorowy_napis = true; odswiezPrzyciskZapisu(); });

// ---------- Film (długie nagrywanie) ----------
sprawdz((await strona.textContent("#film")).trim() === "Nagraj film", `przycisk filmu: „${await strona.textContent("#film")}”`);
await strona.click("#film");
sprawdz((await strona.evaluate(() => window.__filmy)) === 1, "„Nagraj film” nie trafia do rdzenia");
await strona.evaluate(() => pokazStan({ ...stan, film: 3725 }));
sprawdz((await strona.textContent("#film")).trim() === "1:02:05" && (await strona.locator("#film.trwa").count()) === 1, `trwający film: „${await strona.textContent("#film")}”`);
await strona.waitForTimeout(1100);
sprawdz((await strona.textContent("#film")).trim() !== "1:02:05", "czas filmu na przycisku stoi w miejscu");
await zrzut("0b-film-trwa");
await strona.evaluate(() => pokazStan({ ...stan, film: null, film_zapis: true }));
sprawdz(await strona.isDisabled("#film"), "przycisk filmu jest klikalny w trakcie składania pliku");
await strona.evaluate(() => pokazStan({ ...stan, film_zapis: false }));
// Zakładka Filmy pokazuje tylko długie nagrania, Klipy — resztę
await strona.evaluate(() => {
  const teraz = Date.now();
  window.__klipy = [
    { sciezka: "C:\\Klipy\\Clipeon_Film_2026-11-11_20-00-00.mp4", nazwa: "Clipeon_Film_2026-11-11_20-00-00.mp4", rozmiar: 4.2e9, czas_ms: teraz, pulpit: false, film: true },
    { sciezka: "C:\\Klipy\\Clipeon_2026-11-11_19-00-00.mp4", nazwa: "Clipeon_2026-11-11_19-00-00.mp4", rozmiar: 50e6, czas_ms: teraz, pulpit: false, film: false },
    { sciezka: "C:\\Klipy\\Clipeon_2026-11-11_18-00-00.mp4", nazwa: "Clipeon_2026-11-11_18-00-00.mp4", rozmiar: 50e6, czas_ms: teraz, pulpit: true, film: false },
  ];
});
await strona.click('[data-zakladka="filmy"]');
await strona.waitForTimeout(200);
sprawdz((await strona.textContent("#biblioteka-tytul")) === "Filmy" && (await strona.locator(".klip").count()) === 1, "zakładka Filmy nie pokazuje samych filmów");
sprawdz((await strona.textContent("#podsumowanie")).startsWith("1 film "), `podsumowanie filmów: „${await strona.textContent("#podsumowanie")}”`);
await zrzut("0c-filmy");
await strona.click('[data-zakladka="klipy"]');
await strona.waitForTimeout(200);
sprawdz((await strona.textContent("#biblioteka-tytul")) === "Klipy" && (await strona.locator(".klip").count()) === 2, "zakładka Klipy pokazuje filmy albo gubi klipy");
sprawdz((await strona.textContent("#podsumowanie")).startsWith("2 klipy "), `podsumowanie klipów: „${await strona.textContent("#podsumowanie")}”`);

// Mleczne szkło: karty rozmywają tło, ale kafelki klipów zostają pełne (koszt karty graficznej)
{
  const szklo = await strona.evaluate(() => {
    const filtr = (sel) => { const el = document.querySelector(sel); return el ? getComputedStyle(el).backdropFilter : "brak elementu " + sel; };
    const gora = getComputedStyle(document.querySelector(".gora"), "::before").backdropFilter;
    return { karta: filtr(".karta:not(.klip)"), klip: filtr(".karta.klip"), gora, samaGora: filtr(".gora") };
  });
  sprawdz(szklo.karta.includes("blur"), `karta nie rozmywa tła: ${szklo.karta}`);
  sprawdz(szklo.klip === "none", `kafelek klipu rozmywa tło (koszt GPU): ${szklo.klip}`);
  sprawdz(szklo.gora.includes("blur"), `pasek górny nie rozmywa tła: ${szklo.gora}`);
  // 1.6.2: rozmycie na samym pasku odcinało je rozwijanemu menu w pasku (karty prześwitywały przez menu)
  sprawdz(szklo.samaGora === "none", `pasek górny sam ma backdrop-filter (menu wyboru gry nie rozmyje kart): ${szklo.samaGora}`);
}

// Kafelki klipów (wariant B, 1.5.6): gra z ikoną na kadrze, „Pulpit · program”, filtry gier nad listą
{
  await strona.evaluate(() => {
    const teraz = Date.now();
    // Kadr: kolorowe niebo z „górami”, żeby zrzut przypominał prawdziwą miniaturę
    const kadr = (odcien) => {
      const c = Object.assign(document.createElement("canvas"), { width: 480, height: 270 });
      const g = c.getContext("2d");
      const niebo = g.createLinearGradient(0, 0, 0, 270);
      niebo.addColorStop(0, `hsl(${odcien} 45% 8%)`);
      niebo.addColorStop(1, `hsl(${odcien} 60% 30%)`);
      g.fillStyle = niebo;
      g.fillRect(0, 0, 480, 270);
      g.fillStyle = `hsl(${odcien} 80% 75%)`;
      g.beginPath();
      g.arc(240, 175, 32, 0, Math.PI * 2);
      g.fill();
      g.fillStyle = `hsl(${odcien} 30% 6%)`;
      g.beginPath();
      g.moveTo(0, 270);
      for (let x = 0; x <= 480; x += 40) g.lineTo(x, 170 + 30 * Math.sin(x / 50 + odcien));
      g.lineTo(480, 270);
      g.fill();
      return c.toDataURL("image/jpeg");
    };
    // Zastępcze ikony (rysunki testowe, nie prawdziwe ikony gier)
    const ikona = (rysuj) => {
      const c = Object.assign(document.createElement("canvas"), { width: 48, height: 48 });
      rysuj(c.getContext("2d"));
      return c.toDataURL("image/png");
    };
    const ikonaV = ikona((g) => {
      g.fillStyle = "#ff4655";
      g.beginPath();
      g.moveTo(4, 8);
      g.lineTo(22, 40);
      g.lineTo(30, 40);
      g.lineTo(12, 8);
      g.fill();
      g.beginPath();
      g.moveTo(44, 8);
      g.lineTo(32, 30);
      g.lineTo(40, 30);
      g.lineTo(44, 22);
      g.fill();
    });
    const ikonaCS = ikona((g) => {
      g.fillStyle = "#1b2838";
      g.beginPath();
      g.arc(24, 24, 22, 0, Math.PI * 2);
      g.fill();
      g.strokeStyle = "#f5a623";
      g.lineWidth = 4;
      g.beginPath();
      g.arc(24, 24, 12, 0, Math.PI * 2);
      g.moveTo(24, 4);
      g.lineTo(24, 44);
      g.moveTo(4, 24);
      g.lineTo(44, 24);
      g.stroke();
    });
    const ikonaPrzegladarki = ikona((g) => {
      ["#ea4335", "#fbbc05", "#34a853"].forEach((kolor, i) => {
        g.fillStyle = kolor;
        g.beginPath();
        g.moveTo(24, 24);
        g.arc(24, 24, 22, (i * 2 * Math.PI) / 3 - Math.PI / 2, ((i + 1) * 2 * Math.PI) / 3 - Math.PI / 2);
        g.fill();
      });
      g.fillStyle = "#fff";
      g.beginPath();
      g.arc(24, 24, 10, 0, Math.PI * 2);
      g.fill();
      g.fillStyle = "#4285f4";
      g.beginPath();
      g.arc(24, 24, 7.5, 0, Math.PI * 2);
      g.fill();
    });
    const k = (nazwa, min, gra, pulpit = false) => ({
      sciezka: `C:\\Klipy\\${nazwa}.mp4`, nazwa: `${nazwa}.mp4`, rozmiar: 48e6, czas_ms: teraz - min * 60000, pulpit, film: false, gra,
    });
    window.__klipy = [
      k("Clipeon_2026-11-28_22-31-00", 1, "Valorant"),
      // Nowy klip: lista nie zna jeszcze gry, poznaje ją dopiero z miniatury
      k("Clipeon_2026-11-28_22-18-00", 2, ""),
      k("Clipeon_Pulpit_2026-11-28_21-57-00", 3, "Google Chrome", true),
      k("Clipeon_2026-11-28_21-40-00", 4, "Valorant"),
      k("Clipeon_2026-11-01_12-00-00", 60 * 24 * 40, ""),
    ];
    window.__miniatury = Object.fromEntries(
      window.__klipy.map((x, i) => [x.sciezka, { obraz: kadr([340, 15, 175, 290, 210][i]), dlugosc: [30, 30, 30, 72, 30][i], gra: i === 1 ? "Counter-Strike 2" : x.gra }]),
    );
    window.__ikony = { Valorant: ikonaV, "Counter-Strike 2": ikonaCS, "Google Chrome": ikonaPrzegladarki };
  });
  await strona.click('[data-zakladka="filmy"]');
  await strona.click('[data-zakladka="klipy"]');
  await strona.waitForTimeout(600);
  const kafelki = () =>
    strona.evaluate(() =>
      [...document.querySelectorAll("#siatka .karta.klip")].map((k) => ({
        nazwa: k.querySelector(".nazwa-klipu").textContent,
        opis: k.querySelector(".pomoc").textContent,
        widoczny: !k.hidden,
        ikona: k.querySelector(".ikona-gry").hidden ? "" : k.querySelector(".ikona-gry img") ? "obrazek" : k.querySelector(".ikona-gry").dataset.litera,
      })),
    );
  const filtry = () => strona.evaluate(() => [...document.querySelectorAll("#filtry .filtr")].map((b) => b.textContent));
  let lista = await kafelki();
  sprawdz(JSON.stringify(lista.map((x) => x.nazwa).slice(0, 4)) === JSON.stringify(["Valorant", "Counter-Strike 2", "Pulpit · Google Chrome", "Valorant"]), `napisy na kafelkach: ${JSON.stringify(lista.map((x) => x.nazwa))}`);
  sprawdz(lista.slice(0, 4).every((x) => x.ikona === "obrazek") && lista[4].ikona === "", `ikony gier na kafelkach: ${JSON.stringify(lista.map((x) => x.ikona))}`);
  sprawdz(/· 48 MB$/.test(lista[0].opis) && !lista[4].opis.includes("·"), `data i rozmiar pod nazwą gry: ${JSON.stringify(lista.map((x) => x.opis))}`);
  sprawdz(JSON.stringify(await filtry()) === JSON.stringify(["Wszystkie5", "Valorant2", "Counter-Strike 21", "Pulpit1", "Inne1"]), `filtry gier: ${JSON.stringify(await filtry())}`);
  // 1.6.1: długość w prawym dolnym rogu kadru, gwiazdka w prawym górnym, napis pod kadrem
  const uklad = await strona.evaluate(() => {
    const k = document.querySelector("#siatka .karta.klip");
    const r = (s) => k.querySelector(s).getBoundingClientRect();
    return { karta: k.getBoundingClientRect(), dlugosc: r(".dlugosc"), opis: r(".opis"), obraz: r(".obraz"), gwiazdka: r(".gwiazdka") };
  });
  sprawdz(uklad.obraz.bottom - uklad.dlugosc.bottom < 20 && uklad.obraz.right - uklad.dlugosc.right < 20, "długość klipu nie jest w prawym dolnym rogu kadru");
  sprawdz(uklad.gwiazdka.top - uklad.obraz.top < 20 && uklad.obraz.right - uklad.gwiazdka.right < 20, "gwiazdka nie jest w prawym górnym rogu kadru");
  sprawdz(uklad.opis.top >= uklad.obraz.bottom - 1 && Math.abs(uklad.opis.bottom - uklad.karta.bottom) < 2, "napis nie jest pod kadrem");
  // Gra bez ikony: pierwsza litera na kolorze z nazwy
  const litera = await strona.evaluate(async () => {
    const znak = document.createElement("span");
    ikonaGry("Nieznana gra", znak);
    await new Promise((r) => setTimeout(r, 50));
    return { litera: znak.dataset.litera, obrazek: !!znak.querySelector("img"), odcien: znak.style.getPropertyValue("--odcien") };
  });
  sprawdz(litera.litera === "N" && !litera.obrazek && litera.odcien !== "", `gra bez ikony nie dostaje litery: ${JSON.stringify(litera)}`);
  await zrzut("0d-kafelki");
  await strona.click('#filtry .filtr[data-grupa="Valorant"]');
  lista = await kafelki();
  sprawdz(lista.filter((x) => x.widoczny).length === 2 && lista.filter((x) => x.widoczny).every((x) => x.nazwa === "Valorant"), "filtr Valorant pokazuje inne klipy");
  sprawdz((await strona.textContent("#podsumowanie")).startsWith("2 klipy "), `podsumowanie po filtrze: „${await strona.textContent("#podsumowanie")}”`);
  // Sekcja daty bez klipów z tej gry znika razem z nagłówkiem
  sprawdz((await strona.locator("#siatka h2.sekcja:visible").count()) === 1, "zostaje pusta sekcja daty po filtrze");
  await strona.click("#siatka .karta.klip:visible .zaznacz");
  await strona.click("#zaznacz-wszystko");
  sprawdz((await strona.textContent("#ile-zaznaczonych")).startsWith("2 "), `„Zaznacz wszystko” bierze klipy spoza filtra: ${await strona.textContent("#ile-zaznaczonych")}`);
  sprawdz((await strona.locator("#siatka .karta.klip.zaznaczony").count()) === 2, "zaznaczone kafelki nie są podświetlone");
  await strona.waitForTimeout(250);
  await zrzut("0e-kafelki-filtr");
  await strona.click("#odznacz");
  await strona.click('#filtry .filtr[data-grupa=""]');
  sprawdz((await kafelki()).every((x) => x.widoczny), "„Wszystkie” nie pokazuje wszystkich klipów");
  // Odświeżenie listy pamięta wybraną grę
  await strona.click('#filtry .filtr[data-grupa="Pulpit"]');
  await strona.click("#odswiez");
  await strona.waitForTimeout(300);
  sprawdz((await kafelki()).filter((x) => x.widoczny).map((x) => x.nazwa).join() === "Pulpit · Google Chrome", "odświeżenie listy gubi wybrany filtr");
  await strona.click('#filtry .filtr[data-grupa=""]');
  // 1.6.1: szukanie gry, plakietka, data, ulubione i wszystko naraz
  const widoczne = async () => (await kafelki()).filter((x) => x.widoczny).map((x) => x.nazwa);
  await strona.click("#szukaj");
  sprawdz(await strona.isVisible("#lista-gier"), "kliknięcie w pole szukania nie rozwija listy gier");
  await strona.keyboard.type("val");
  sprawdz((await widoczne()).join() === "Valorant,Valorant", `wpisanie „val” nie zawęża klipów: ${await widoczne()}`);
  sprawdz((await strona.locator("#lista-gier [role=option]").allTextContents()).join() === "Valorant2", `lista gier po wpisaniu „val”: ${await strona.locator("#lista-gier [role=option]").allTextContents()}`);
  await strona.keyboard.press("Enter");
  sprawdz((await strona.isVisible("#plakietka-gry")) && (await strona.textContent("#plakietka-nazwa")) === "Valorant" && (await strona.inputValue("#szukaj")) === "", "Enter nie zmienia gry w plakietkę w polu");
  sprawdz((await strona.getAttribute('#filtry .filtr[data-grupa="Valorant"]', "aria-pressed")) === "true", "wybrana z listy gra nie podświetla pigułki");
  await zrzut("0f-szukanie-plakietka");
  await strona.keyboard.press("Backspace");
  sprawdz(await strona.isHidden("#plakietka-gry") && (await widoczne()).length === 5, "Backspace w pustym polu nie zdejmuje plakietki");
  await strona.keyboard.press("Escape");
  await strona.keyboard.press("Escape");
  // Data: ostatnie 7 dni chowa klip sprzed 40 dni; kalendarz ma kropki w dniach z klipami
  await strona.click("#przycisk-daty");
  sprawdz(await strona.isVisible("#menu-daty"), "przycisk daty nie otwiera kalendarza");
  sprawdz((await strona.locator("#kalendarz-dni .dzien.ma-klipy").count()) >= 1, "kalendarz nie zaznacza dni z klipami");
  await strona.click('#daty-szybkie [data-data="7"]');
  sprawdz((await widoczne()).length === 4 && (await strona.textContent("#przycisk-daty")).includes("Ostatnie 7 dni"), `„Ostatnie 7 dni”: ${await widoczne()}`);
  await strona.click("#przycisk-daty");
  await strona.click("#kalendarz-dni .dzien.dzis");
  const dzisiejsze = await strona.evaluate(() => kolejnosc.filter((k) => new Date(k.czas_ms).toDateString() === new Date().toDateString()).length);
  sprawdz((await widoczne()).length === dzisiejsze && (await strona.isHidden("#menu-daty")), `dzień z kalendarza: ${(await widoczne()).length} zamiast ${dzisiejsze}`);
  // Gwiazdka: klik nie otwiera klipu, zapisuje się, a filtr „Ulubione” pokazuje tylko gwiazdki
  await strona.click("#siatka .karta.klip:visible >> nth=0");
  await strona.click("#odtw-zamknij");
  await strona.waitForTimeout(150);
  await strona.hover("#siatka .karta.klip:visible >> nth=0");
  await strona.click("#siatka .karta.klip:visible >> nth=0 >> .gwiazdka");
  sprawdz(await strona.isHidden("#odtwarzacz"), "kliknięcie gwiazdki otwiera klip");
  const ulubione = await strona.evaluate(() => window.__ulubione);
  sprawdz(ulubione?.length === 1 && ulubione[0].ulubiony === true, `gwiazdka nie zapisuje ulubionego: ${JSON.stringify(ulubione)}`);
  sprawdz((await strona.locator("#siatka .karta.klip.ulubiony").count()) === 1, "kafelek z gwiazdką nie jest oznaczony");
  await strona.click("#filtr-ulubione");
  sprawdz((await widoczne()).length === 1, `„Ulubione” razem z dniem: ${await widoczne()}`);
  // Wszystko naraz bez wyników: „Nic nie pasuje” i „Wyczyść filtry”
  await strona.click('#filtry .filtr[data-grupa="Pulpit"]');
  sprawdz(await strona.isVisible("#nic-nie-pasuje"), "brak „Nic nie pasuje”, gdy filtry niczego nie zostawiły");
  await zrzut("0g-nic-nie-pasuje");
  await strona.click("#wyczysc-filtry");
  sprawdz((await widoczne()).length === 5 && (await strona.textContent("#przycisk-daty")).includes("Kiedykolwiek") && (await strona.getAttribute("#filtr-ulubione", "aria-pressed")) === "false", "„Wyczyść filtry” nie czyści wszystkiego");
  // Gwiazdka w menu pod prawym przyciskiem i w edytorze
  await strona.click("#siatka .karta.klip >> nth=0", { button: "right" });
  sprawdz((await strona.textContent("#menu")).includes("Usuń z ulubionych"), "menu ulubionego klipu nie ma „Usuń z ulubionych”");
  await strona.keyboard.press("Escape");
  await strona.click("#siatka .karta.klip >> nth=0");
  sprawdz((await strona.getAttribute("#odtw-ulubiony", "aria-pressed")) === "true", "gwiazdka w edytorze nie pokazuje ulubionego");
  await strona.click("#odtw-zamknij");
  await strona.waitForTimeout(150);
  // „Zmień nazwę”: pole nad napisem kafelka, Enter zapisuje, nowa nazwa na kafelku i w szukaniu
  await strona.click("#siatka .karta.klip >> nth=0", { button: "right" });
  await strona.click('#menu button:has-text("Zmień nazwę")');
  sprawdz(await strona.isVisible(".pole-nazwy"), "brak pola „Zmień nazwę”");
  await strona.fill(".pole-nazwy", "Ace na Mirage");
  await zrzut("0h-zmien-nazwe");
  await strona.keyboard.press("Enter");
  await strona.waitForTimeout(300);
  sprawdz(await strona.isHidden("#odtwarzacz") && (await strona.locator(".pole-nazwy").count()) === 0, "Enter w polu nazwy otwiera klip albo zostawia pole");
  sprawdz((await strona.textContent("#siatka .karta.klip >> nth=0 >> .nazwa-klipu")) === "Ace na Mirage", `kafelek nie pokazuje nowej nazwy: ${await strona.textContent("#siatka .karta.klip >> nth=0 >> .nazwa-klipu")}`);
  await zrzut("0i-nowa-nazwa");
  // Filmy mają własne filtry
  await strona.click('#filtry .filtr[data-grupa="Valorant"]');
  await strona.evaluate(() => { filtry.filmy.ulubione = true; });
  sprawdz((await strona.evaluate(() => filtry.klipy.gra)) === "Valorant" && !(await strona.evaluate(() => filtry.klipy.ulubione)), "filtry Klipów i Filmów się mieszają");
  await strona.evaluate(() => { filtry.filmy.ulubione = false; });
  await strona.click('#filtry .filtr[data-grupa=""]');
  // Ctrl+F przenosi do pola szukania
  await strona.mouse.click(5, 300);
  await strona.keyboard.press("Control+f");
  sprawdz((await strona.evaluate(() => document.activeElement?.id)) === "szukaj", "Ctrl+F nie przenosi do szukania");
  await strona.keyboard.press("Escape");
  await strona.keyboard.press("Escape");
  // Wiele gier: 5 ostatnio granych i „+ N gier”, które rozwija listę wszystkich
  const zapasKlipow = await strona.evaluate(() => {
    const stare = window.__klipy;
    window.__klipy = Array.from({ length: 20 }, (_, i) => ({ sciezka: `C:\\Klipy\\g${i}.mp4`, nazwa: `g${i}.mp4`, rozmiar: 1e6, czas_ms: Date.now() - i * 60000, pulpit: false, film: false, gra: `Gra ${i + 1}` }));
    return stare;
  });
  await strona.click("#odswiez");
  await strona.waitForTimeout(300);
  sprawdz(JSON.stringify(await filtry()) === JSON.stringify(["Wszystkie20", "Gra 11", "Gra 21", "Gra 31", "Gra 41", "Gra 51", "+ 15 gier"]), `pigułki przy 20 grach: ${JSON.stringify(await filtry())}`);
  await strona.click("#filtry .filtr.wiecej");
  sprawdz((await strona.locator("#lista-gier [role=option]").count()) === 20, "„+ N gier” nie rozwija listy wszystkich gier");
  await strona.keyboard.press("Escape");
  await strona.keyboard.press("Escape");
  await strona.evaluate((k) => (window.__klipy = k), zapasKlipow);
  await strona.click("#odswiez");
  await strona.waitForTimeout(300);

  // Tylko jedna grupa — filtrów nie ma
  await strona.evaluate(() => (window.__klipy = window.__klipy.filter((x) => x.gra === "Valorant")));
  await strona.click("#odswiez");
  await strona.waitForTimeout(300);
  sprawdz(await strona.isHidden("#filtry"), "filtry widoczne przy klipach jednej gry");
  await strona.evaluate(() => {
    window.__miniatury = null;
    window.__ikony = null;
  });
}
await strona.evaluate(() => (window.__klipy = []));
await strona.click('[data-zakladka="filmy"]');
await strona.waitForTimeout(200);
sprawdz((await strona.textContent("#pusto-tytul")) === "Brak filmów" && (await strona.textContent("#pusto-tekst")).includes("Alt+F9"), "pusta zakładka Filmy nie podpowiada skrótu");
await strona.click('[data-zakladka="klipy"]');
await strona.waitForTimeout(100);

// Tryb gry: zamiast wyboru ekranu lista działających gier
await strona.click("#wybor");
await strona.waitForSelector("#lista-wyboru [role=option]", { timeout: 3000 }).catch(() => {});
await zrzut("1-pasek-gry");
const gry = await strona.locator("#lista-wyboru [role=option]").allTextContents();
sprawdz(gry.some((t) => t.includes("Druga gra")), `lista na pasku nie pokazuje gier: ${JSON.stringify(gry)}`);
const druga = strona.locator("#lista-wyboru [role=option]", { hasText: "Druga gra" });
if (await druga.count()) await druga.click();
await strona.waitForTimeout(100);
sprawdz((await strona.evaluate(() => window.__wybranaGra?.proces)) === "druga.exe", "wybór gry z paska nie trafił do rdzenia");

// Ustawienia: w prostym widoku „Który mikrofon” jest tylko przy włączonym mikrofonie; „Dla nerdów” widać
// listę zawsze, a wybór urządzenia przy wyłączonym „Mój mikrofon” go włącza
await strona.click('[data-zakladka="ustawienia"]');
await strona.waitForTimeout(300);
await zrzut("2-ustawienia");
// 1.6.2: lista wyboru gry otwarta nad Ustawieniami — karty pod nią nie mogą jej przykrywać
await strona.click("#wybor");
await strona.waitForSelector("#lista-wyboru [role=option]", { timeout: 3000 }).catch(() => {});
await zrzut("2-ustawienia-lista-gier");
{
  const naWierzchu = await strona.evaluate(() => {
    const lista = document.getElementById("lista-wyboru");
    return [...lista.querySelectorAll("[role=option]")].map((o) => {
      const r = o.getBoundingClientRect();
      const el = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
      return lista.contains(el) ? "ok" : `${o.textContent.slice(0, 20)} przykryte przez ${el?.className || el?.tagName}`;
    });
  });
  sprawdz(naWierzchu.length > 0 && naWierzchu.every((x) => x === "ok"), `lista wyboru gry jest pod kartami: ${JSON.stringify(naWierzchu)}`);
}
await strona.keyboard.press("Escape");
await strona.mouse.click(5, 300);
await strona.waitForTimeout(100);
const mik = strona.locator("#mikrofon-urzadzenie");
sprawdz(!(await strona.isChecked("#mikrofon")) && (await mik.isHidden()), "prosty widok pokazuje „Który mikrofon” przy wyłączonym mikrofonie");
await strona.click('label[for="dla-nerdow"]');
await strona.waitForTimeout(100);
sprawdz(!(await mik.isDisabled()), "lista mikrofonów jest wyłączona");
sprawdz((await mik.locator("option").count()) === 3, "lista mikrofonów nie ma wszystkich urządzeń");
if (await mik.isVisible()) await mik.selectOption("m2");
sprawdz(await strona.isChecked("#mikrofon"), "wybranie mikrofonu nie włączyło „Mój mikrofon”");
await strona.click('label[for="dla-nerdow"]');
await strona.waitForTimeout(100);
sprawdz(await mik.isVisible(), "prosty widok nie pokazuje „Który mikrofon” przy włączonym mikrofonie");
// Skróty mają własną sekcję i krótkie nazwy (bez „Skrót do…”)
sprawdz((await strona.locator(".grupa:has(#skrot) > h2").textContent()) === "Skróty", "skróty nie mają osobnej sekcji „Skróty”");
sprawdz(!/Skrót do/.test(await strona.textContent("#formularz")), "w ustawieniach zostało „Skrót do…”");
sprawdz((await strona.locator("#gra").count()) === 0, "pole „Gra” zostało w ustawieniach");

// „Mój głos”: dwa przyciski zamiast przełącznika
// „Edytor zaczyna od” zniknęło z ustawień
sprawdz(!/Edytor zaczyna od|Bez głosu/.test(await strona.textContent("#formularz")), "w ustawieniach zostało „Edytor zaczyna od”");

// Prosty widok (domyślny): same nazwy presetów, bez opisów, liczb i Zaawansowanych
sprawdz(!(await strona.isChecked("#dla-nerdow")), "„Dla nerdów” jest domyślnie włączone");
{
  const proste = await strona.evaluate(() => {
    const widac = (el) => el && el.offsetParent !== null && getComputedStyle(el).display !== "none";
    return {
      opisy: [...document.querySelectorAll("#formularz .ust .opis .pomoc:not(.uwaga):not(.sciezka)")].filter(widac).map((el) => el.id || el.textContent.slice(0, 30)),
      pola: ["fps", "bitrate", "fps-pulpitu", "bitrate-pulpitu", "enkoder", "metoda", "ram", "jakosc-filmu"].filter((id) => widac($(id))),
      liczby: [...document.querySelectorAll(".presety small")].filter(widac).length,
      ekran: widac($("monitor")),
      nazwy: [...document.querySelectorAll("#presety .segment:not([hidden]) span")].map((el) => el.textContent),
      filmy: [...document.querySelectorAll("#presety-filmu .segment span")].map((el) => el.textContent),
      folder: widac($("folder")),
    };
  });
  sprawdz(proste.opisy.length === 0, `w prostym widoku widać opisy: ${proste.opisy.join(" | ")}`);
  sprawdz(proste.pola.length === 0, `w prostym widoku widać pola dla nerdów: ${proste.pola.join(", ")}`);
  sprawdz(proste.liczby === 0, "w prostym widoku przyciski jakości pokazują klatki i Mb/s");
  sprawdz(!proste.ekran, "przy jednym monitorze widać wybór ekranu");
  sprawdz(proste.nazwy.join(",") === "Lekka,Standard,Najwyższa", `przyciski jakości gry: ${proste.nazwy}`);
  sprawdz(proste.filmy.join(",") === "Oryginał,Mniejszy,Najmniejszy", `przyciski rozmiaru filmów: ${proste.filmy}`);
  sprawdz(proste.folder, "w prostym widoku nie widać folderu klipów");
}
await zrzut("2b-ustawienia-proste");
// Komenda głosowa to „troll opcja”: w prostym widoku krótkie ostrzeżenie, dla nerdów pełne
sprawdz(await strona.isVisible("p.beka-ostrzezenie.tylko-prosty") && await strona.isHidden("p.pomoc.beka-ostrzezenie"), "w prostym widoku nie widać ostrzeżenia „Bardzo wadliwe” przy komendzie głosowej");
// Komenda głosowa: w prostym widoku nauka widoczna dopiero po włączeniu; 3 powtórzenia frazy włączają
// przełącznik (niezapisana zmiana), a nauczoną frazę można zapomnieć
sprawdz(await strona.isHidden("#glos-nauka"), "nauka frazy widoczna przy wyłączonej komendzie głosowej");
await strona.click('label:has(#glos)');
sprawdz(await strona.isVisible("#glos-nauka") && await strona.isVisible("#glos-uwaga"), "po włączeniu komendy głosowej nie widać nauki i uwagi o mikrofonie");
await strona.click('label:has(#glos)');
sprawdz(!(await strona.isChecked("#glos")), "przełącznik komendy głosowej się zaciął");
const mikrofonPrzed = await strona.isChecked("#mikrofon");
await strona.evaluate(() => { $("glos").checked = true; $("mikrofon").checked = true; odswiezFormularz(); });
await strona.click("#glos-naucz");
await strona.waitForFunction(() => /Gotowe/.test(document.getElementById("glos-stan").textContent), null, { timeout: 3000 }).catch(() => {});
sprawdz(/Gotowe/.test(await strona.textContent("#glos-stan")), `nauka frazy się nie skończyła: ${await strona.textContent("#glos-stan")}`);
sprawdz((await strona.evaluate(() => window.__probkiGlosu)) === 3, "nauka frazy nie wzięła 3 powtórzeń");
sprawdz(await strona.isHidden("#glos-uwaga"), "po nauce została uwaga o komendzie głosowej");
await strona.locator("#glos-nauka").scrollIntoViewIfNeeded();
await zrzut("2c-komenda-glosowa");
sprawdz((await strona.textContent("#glos-naucz")) === "Naucz od nowa" && await strona.isVisible("#glos-usun"), "po nauce brak „Naucz od nowa” i „Zapomnij frazę”");
sprawdz((await strona.evaluate(() => zmienioneUstawienia())).includes("glos"), "włączenie komendy głosowej nie jest niezapisaną zmianą");
await strona.click("#glos-usun");
await strona.waitForTimeout(50);
sprawdz((await strona.evaluate(() => window.__glosUsuniety)) && await strona.isHidden("#glos-usun"), "„Zapomnij frazę” nie działa");
await strona.evaluate((m) => { $("glos").checked = false; $("mikrofon").checked = m; odswiezFormularz(); }, mikrofonPrzed);
// Rozmiar filmów przyciskiem: zmienia ukryte pole i daje niezapisaną zmianę
await strona.click('#presety-filmu .segment[data-format="av1"]');
sprawdz((await strona.inputValue("#format-filmu")) === "av1" && (await strona.locator('#presety-filmu .segment.wybrany[data-format="av1"]').count()) === 1, "przycisk rozmiaru filmów nie zmienia wyboru");
sprawdz((await strona.evaluate(() => zmienioneUstawienia())).includes("format_filmu"), "zmiana rozmiaru filmów nie jest niezapisaną zmianą");
await strona.click('#presety-filmu .segment[data-format="bez_zmian"]');
// Wartości spoza presetów: widać „Własne” zamiast pustego wyboru
await strona.evaluate(() => { $("fps").value = 45; $("fps").dispatchEvent(new Event("input", { bubbles: true })); });
sprawdz(await strona.isVisible("#presety .segment.wlasne"), "własne klatki/s nie pokazują „Własne”");
await strona.evaluate(() => { $("fps").value = 60; $("fps").dispatchEvent(new Event("input", { bubbles: true })); });
sprawdz(await strona.isHidden("#presety .segment.wlasne"), "„Własne” nie znika po powrocie do presetu");
// „Dla nerdów” działa od razu, bez paska zapisu, i jest pamiętane
const zmianyPrzed = await strona.evaluate(() => zmienioneUstawienia().join());
await strona.click('label[for="dla-nerdow"]');
sprawdz(await strona.isVisible("#fps") && await strona.isVisible("#enkoder") && await strona.isVisible("#ram"), "„Dla nerdów” nie pokazuje pól i Zaawansowanych");
sprawdz((await strona.evaluate(() => zmienioneUstawienia().join())) === zmianyPrzed, "„Dla nerdów” udaje niezapisaną zmianę ustawień");
sprawdz((await strona.evaluate(() => localStorage.getItem("clipeon.dlaNerdow"))) === "1", "„Dla nerdów” nie jest zapamiętane");
sprawdz(await strona.isVisible("p.pomoc.beka-ostrzezenie") && await strona.isHidden("p.beka-ostrzezenie.tylko-prosty"), "dla nerdów nie widać pełnego ostrzeżenia o troll opcji (albo zostało krótkie)");

// „Zaawansowane” leżą zaraz pod Systemem (ta sama kolumna) i widać je w trybie „Dla nerdów”
sprawdz(await strona.isVisible("#enkoder"), "„Zaawansowane” nie są widoczne w trybie „Dla nerdów”");
await zrzut("3-zaawansowane");
sprawdz(await strona.evaluate(() => document.querySelector(".karta.zaawansowane").closest(".grupa") === document.getElementById("autostart").closest(".grupa")), "„Zaawansowane” nie są pod Systemem");

// ---------- Jakość nagrywania: karty Gra / Pulpit / Filmy ----------
// Klatki pulpitu widać od razu (w 1.4.3 były w zwiniętym wierszu i tester zmieniał klatki gry)
for (const id of ["fps", "bitrate", "fps-pulpitu", "bitrate-pulpitu", "monitor", "monitor-pulpitu", "presety-filmu"]) {
  sprawdz(await strona.isVisible(`#${id}`), `pole #${id} nie jest widoczne bez rozwijania`);
}
sprawdz((await strona.locator("details").count()) === 0, "w ustawieniach zostały zwijane wiersze");
// Trzy karty obok siebie, a każde pole leży w swojej karcie
const karty = await strona.evaluate(() => ["jakosc-gra", "jakosc-pulpit", "jakosc-filmy"].map((id) => Math.round($(id).getBoundingClientRect().top)));
sprawdz(new Set(karty).size === 1, `karty jakości nie leżą obok siebie: ${karty}`);
sprawdz(await strona.evaluate(() => $("fps-pulpitu").closest(".karta") === $("jakosc-pulpit") && $("fps").closest(".karta") === $("jakosc-gra") && $("format-filmu").closest(".karta") === $("jakosc-filmy")), "pola jakości są w złych kartach");
// Etykiety mówią, który tryb zmieniają
sprawdz((await strona.textContent('label:has(#fps-pulpitu)')).includes("pulpitu") && (await strona.textContent('label:has(#fps)')).includes("gry"), "etykiety klatek nie mówią, czy to gra, czy pulpit");
// Karta trybu, który nagrywa, jest podświetlona; plakietka idzie za przełącznikiem
sprawdz((await strona.isVisible("#jakosc-gra .plakietka")) && (await strona.isHidden("#jakosc-pulpit .plakietka")), "karta gry nie jest oznaczona jako nagrywająca");
await strona.evaluate(() => pokazStan({ ...stan, tryb: "pulpit" }));
sprawdz((await strona.isVisible("#jakosc-pulpit .plakietka")) && (await strona.isHidden("#jakosc-gra .plakietka")), "plakietka „Nagrywa teraz” nie przechodzi na pulpit");
sprawdz((await strona.textContent("#jakosc-filmu")).includes("Pulpit · 30 kl./s"), `karta filmów nie mówi, w jakiej jakości nagra film: „${await strona.textContent("#jakosc-filmu")}”`);
sprawdz((await strona.textContent("#status-tekst")) === "Nagrywa pulpit · 30 kl./s", `status nie mówi, ile klatek nagrywa pulpit: „${await strona.textContent("#status-tekst")}”`);
await zrzut("2a-jakosc-pulpit");
await strona.evaluate(() => pokazStan({ ...stan, tryb: "gra" }));
// Ekran 144 Hz: więcej klatek nic nie da
await strona.fill("#fps-pulpitu", "200");
sprawdz((await strona.textContent("#hz-pulpitu")).includes("144"), "brak uwagi, że ekran 144 Hz nie da 200 kl./s");
await strona.fill("#fps-pulpitu", "30");
sprawdz((await strona.textContent("#hz-pulpitu")) === "", "uwaga o odświeżaniu ekranu nie znika");

// ---------- Pasek zapisu i niezapisane zmiany ----------
// Gotowe ustawienie pulpitu zmienia tylko pulpit
await strona.click('#presety-pulpitu .segment:has-text("Płynna")');
sprawdz((await strona.inputValue("#fps-pulpitu")) === "60" && (await strona.inputValue("#fps")) === "60" && (await strona.inputValue("#bitrate")) === "20", "gotowe ustawienie pulpitu zmieniło grę");
sprawdz(await strona.isVisible("#pasek-zapisu"), "po zmianie nie widać paska zapisu");
sprawdz(await strona.evaluate(() => $("fps-pulpitu").closest("label").classList.contains("zmienione-pole")), "zmienione pole nie jest zaznaczone");
// Pasek leży na środku dołu okna, a przycisk jest duży
const pasek = await strona.locator("#pasek-zapisu").boundingBox();
const okno = strona.viewportSize();
sprawdz(Math.abs(pasek.x + pasek.width / 2 - okno.width / 2) < 4 && pasek.y + pasek.height > okno.height - 60, `pasek zapisu nie jest na środku dołu: ${JSON.stringify(pasek)}`);
sprawdz((await strona.locator("#zapisz-ustawienia").boundingBox()).height >= 40, "przycisk „Zapisz zmiany” jest mały");
await zrzut("2b-pasek-zapisu");
// Wyjście do innej zakładki: pytanie, „Wróć” zostawia w ustawieniach ze zmianami
await strona.click('[data-zakladka="klipy"]');
sprawdz(await strona.isVisible("#pytanie-zmiany"), "wyjście z ustawień bez zapisu nie pyta o zmiany");
sprawdz((await strona.textContent("#pytanie-lista")).includes("Pulpit: klatki/s"), `pytanie nie mówi, co zmieniono: „${await strona.textContent("#pytanie-lista")}”`);
await zrzut("2c-pytanie");
await strona.click("#pytanie-wroc");
sprawdz((await strona.isVisible("#widok-ustawienia")) && (await strona.inputValue("#fps-pulpitu")) === "60", "„Wróć do ustawień” nie zostawia zmian");
// Kliknięcie zakładki Ustawienia, gdy już je widać, nie kasuje zmian (mikrofon „sam się zmieniał”)
await strona.click('[data-zakladka="ustawienia"]');
await strona.waitForTimeout(100);
sprawdz((await strona.inputValue("#fps-pulpitu")) === "60", "ponowne kliknięcie „Ustawienia” skasowało niezapisane zmiany");
// „Nie zapisuj”: wychodzi, nic nie wysyła, a po powrocie są zapisane wartości
await strona.click('[data-zakladka="klipy"]');
await strona.click("#pytanie-odrzuc");
await strona.waitForTimeout(100);
sprawdz((await strona.isVisible("#widok-klipy")) && !(await strona.evaluate(() => window.__zapisane)), "„Nie zapisuj” nie wychodzi albo coś zapisało");
await strona.click('[data-zakladka="ustawienia"]');
await strona.waitForTimeout(300);
sprawdz((await strona.inputValue("#fps-pulpitu")) === "30" && (await strona.isHidden("#pasek-zapisu")), "po „Nie zapisuj” formularz nie wrócił do zapisanych wartości");
// Zamknięcie okna ze zmianami: pytanie, „Zapisz” zapisuje i dopiero wtedy zamyka
await strona.selectOption("#mikrofon-urzadzenie", "m2");
await strona.fill("#bitrate-pulpitu", "16");
const zamkniecie = strona.evaluate(() => {
  let zatrzymane = false;
  return window.__przyZamknieciu({ preventDefault: () => (zatrzymane = true) }).then(() => zatrzymane);
});
await strona.waitForTimeout(100);
sprawdz(await strona.isVisible("#pytanie-zmiany"), "zamknięcie okna ze zmianami nie pyta o zapis");
sprawdz(!(await strona.evaluate(() => window.__zniszczone)), "okno zamknęło się przed odpowiedzią");
await strona.click("#pytanie-zapisz");
sprawdz(await zamkniecie, "zamknięcie okna nie zostało wstrzymane");
await strona.waitForTimeout(100);
sprawdz((await strona.evaluate(() => [window.__zapisane?.cfg.bitrate_pulpitu_mbps, window.__zniszczone])).join() === "16,1", "„Zapisz” w pytaniu nie zapisał albo nie zamknął okna");
sprawdz(await strona.evaluate(() => $("pasek-zapisu").classList.contains("zapisano")), "po zapisie pasek nie mówi „Zapisano”");
// Bez zmian okno zamyka się bez pytania
sprawdz(!(await strona.evaluate(() => { let z = false; window.__przyZamknieciu({ preventDefault: () => (z = true) }); return z; })), "zamknięcie bez zmian jest wstrzymywane");

// Suwak sekund przyskakuje do równych wartości przy przeciąganiu myszką (strzałki dalej chodzą co 5 s)
await strona.locator("#bufor").scrollIntoViewIfNeeded();
const suwakR = await strona.locator("#bufor").boundingBox();
const naSuwaku = (s) => suwakR.x + 8 + ((suwakR.width - 16) * (s - 5)) / 595;
await strona.mouse.move(naSuwaku(30), suwakR.y + suwakR.height / 2);
await strona.mouse.down();
await strona.mouse.move(naSuwaku(64), suwakR.y + suwakR.height / 2, { steps: 4 });
sprawdz((await strona.inputValue("#bufor")) === "60" && (await strona.textContent("#bufor-wartosc")) === "1 min", `suwak nie przyskakuje do 1 min: ${await strona.inputValue("#bufor")} / „${await strona.textContent("#bufor-wartosc")}”`);
await strona.mouse.move(naSuwaku(75), suwakR.y + suwakR.height / 2, { steps: 4 });
sprawdz((await strona.inputValue("#bufor")) === "75", `suwak nie pozwala ustawić wartości między równymi: ${await strona.inputValue("#bufor")}`);
await strona.mouse.move(naSuwaku(31), suwakR.y + suwakR.height / 2, { steps: 4 });
await strona.mouse.up();
sprawdz((await strona.inputValue("#bufor")) === "30", `suwak nie wraca na 30 s: ${await strona.inputValue("#bufor")}`);
await strona.focus("#bufor");
await strona.keyboard.press("ArrowRight");
sprawdz((await strona.inputValue("#bufor")) === "35", `strzałka na suwaku: ${await strona.inputValue("#bufor")}`);
await strona.keyboard.press("ArrowLeft");
sprawdz((await strona.locator("#bufor-kreski i").count()) === 10, "pod suwakiem nie ma kresek co minutę");

// Zapis ustawień (z pytania przy zamykaniu okna) wysyła wszystkie pola z formularza
const zapisane = await strona.evaluate(() => window.__zapisane);
sprawdz(zapisane, "„Zapisz ustawienia” nic nie wysłał");
if (zapisane) {
  const c = zapisane.cfg;
  const oczekiwane = { podpis_w_pliku: true, mikrofon: true, mikrofon_urzadzenie: "m2", bufor_sekundy: 30, fps: 60, fps_pulpitu: 30, bitrate_pulpitu_mbps: 16, skrot: "Alt+F10", skrot_filmu: "Alt+F9", animowane_tlo: true, kolorowy_napis: true, sprzatanie_dni: 0 };
  for (const [k, v] of Object.entries(oczekiwane)) sprawdz(c[k] === v, `zapis ustawień: ${k} = ${JSON.stringify(c[k])}, oczekiwano ${JSON.stringify(v)}`);
}

// Suwak „Ile ostatnich sekund” nie może skakać: wiersz ma tę samą wysokość, a suwak to samo miejsce
for (const szerokosc of [1100, 900, 820]) {
  await strona.setViewportSize({ width: szerokosc, height: 800 });
  await strona.waitForTimeout(50);
  const pomiary = new Set();
  for (const s of [5, 60, 135, 200, 310, 600]) {
    const p = await strona.evaluate((s) => {
      const b = document.getElementById("bufor");
      b.value = s;
      b.dispatchEvent(new Event("input", { bubbles: true }));
      const r = b.getBoundingClientRect();
      return `${Math.round(r.top)}:${Math.round(r.left)}:${Math.round(r.width)}:${Math.round(b.closest(".ust").getBoundingClientRect().height)}`;
    }, s);
    pomiary.add(p);
  }
  sprawdz(pomiary.size === 1, `suwak „Ile ostatnich sekund” skacze przy oknie ${szerokosc} px: ${[...pomiary].join(" | ")}`);
}
await strona.setViewportSize({ width: 1100, height: 800 });

// Sposób przechwytywania: bez napisów o żółtej ramce, za to widać, którym sposobem Clipeon nagrywa teraz
sprawdz(!/żółt/i.test(await strona.textContent("#formularz")), "w ustawieniach został napis o żółtej ramce");
sprawdz((await strona.textContent("#metoda-teraz")).includes("Desktop Duplication"), `brak informacji o używanym sposobie przechwytywania: „${await strona.textContent("#metoda-teraz")}”`);
await strona.evaluate(() => pokazStan({ ...stan, droga: "potok", ramka: true }));
sprawdz((await strona.textContent("#metoda-teraz")).includes("Tryb zgodności"), "informacja o sposobie przechwytywania nie idzie za stanem");
await strona.evaluate(() => pokazStan({ ...stan, droga: "dda", ramka: false }));

// ---------- Ustawianie skrótu ----------
const wstrzymania = () => strona.evaluate(() => window.__wstrzymania || []);
await strona.click("#skrot");
sprawdz((await wstrzymania()).at(-1) === true, "kliknięcie pola skrótu nie wyłącza skrótów Clipeona");
// Wciskane klawisze widać od razu, na szaro
await strona.keyboard.down("Control");
await strona.keyboard.down("Shift");
sprawdz((await strona.textContent("#skrot")) === "Ctrl + Shift + …", `podgląd wciskanych klawiszy: „${await strona.textContent("#skrot")}”`);
const [szary, zwykly] = await strona.evaluate(() => [getComputedStyle($("skrot")).color, getComputedStyle($("skrot-filmu")).color]);
sprawdz(szary !== zwykly, "podgląd wciskanych klawiszy nie jest szary");
await zrzut("3a-skrot-podglad");
await strona.keyboard.up("Shift");
sprawdz((await strona.textContent("#skrot")) === "Ctrl + …", "puszczony klawisz zostaje w podglądzie skrótu");
await strona.keyboard.down("F8");
await strona.keyboard.up("F8");
await strona.keyboard.up("Control");
sprawdz((await strona.textContent("#skrot")) === "Ctrl+F8" && (await strona.evaluate(() => $("skrot").dataset.wartosc)) === "Ctrl+F8", `nowy skrót nie został przyjęty: „${await strona.textContent("#skrot")}”`);
sprawdz((await wstrzymania()).at(-1) === false, "po ustawieniu skrótu skróty Clipeona nie wracają");
// Esc anuluje i też przywraca skróty
await strona.click("#skrot");
await strona.keyboard.press("Escape");
sprawdz((await strona.textContent("#skrot")) === "Ctrl+F8" && (await wstrzymania()).at(-1) === false, "Esc nie anuluje ustawiania skrótu");
// Skrót filmu: nie może być taki sam jak skrót klipu, a Delete go usuwa
await strona.click("#skrot-filmu");
await strona.keyboard.press("Control+F8");
sprawdz((await strona.textContent("#skrot-filmu")).includes("zajęty"), "skrót filmu dał się ustawić taki sam jak skrót klipu");
await strona.keyboard.press("Delete");
sprawdz((await strona.textContent("#skrot-filmu")) === "Bez skrótu" && (await strona.evaluate(() => $("skrot-filmu").dataset.wartosc)) === "", "Delete nie usuwa skrótu filmu");
// Utrata fokusu okna w trakcie ustawiania: skróty wracają
await strona.click("#skrot-filmu");
await strona.evaluate(() => window.dispatchEvent(new Event("blur")));
sprawdz((await wstrzymania()).at(-1) === false && (await strona.locator(".pole-skrotu.nasluch").count()) === 0, "po przejściu do innego okna skróty zostają wyłączone");
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);
const zeSkrotami = await strona.evaluate(() => window.__zapisane.cfg);
sprawdz(zeSkrotami.skrot === "Ctrl+F8" && zeSkrotami.skrot_filmu === "", `zapis skrótów: ${JSON.stringify([zeSkrotami.skrot, zeSkrotami.skrot_filmu])}`);
// Rozmiar filmów: wybór trafia do ustawień, a podpowiedź mówi, ile zajmie godzina nagrania
sprawdz((await strona.locator("#format-filmu option").count()) === 3 && (await strona.locator("#presety-filmu .segment").count()) === 3, "„Rozmiar filmów” nie ma formatów z rdzenia");
sprawdz((await strona.textContent("#format-filmu-uwaga")).includes("9.2 GB"), `podpowiedź rozmiaru filmu: „${await strona.textContent("#format-filmu-uwaga")}”`);
await strona.click('#presety-filmu .segment[data-format="hevc"]');
sprawdz((await strona.textContent("#format-filmu-uwaga")).includes("4.3 GB"), `podpowiedź rozmiaru filmu HEVC: „${await strona.textContent("#format-filmu-uwaga")}”`);
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);
sprawdz((await strona.evaluate(() => window.__zapisane.cfg.format_filmu)) === "hevc", "wybrany rozmiar filmów nie trafia do ustawień");
// Zmniejszanie filmu w tle widać w bibliotece
await strona.evaluate(() => pokazStan({ ...stan, film_zmniejszanie: 42 }));
sprawdz((await strona.evaluate(() => !$("film-zmniejszanie").hidden && $("film-zmniejszanie").textContent.includes("42%"))), "postęp zmniejszania filmu nie jest pokazany");
await strona.evaluate(() => pokazStan({ ...stan, film_zmniejszanie: null }));
sprawdz(await strona.evaluate(() => $("film-zmniejszanie").hidden), "napis o zmniejszaniu filmu nie znika");

// Wyłączone „Animowane tło” chowa tło od razu po zapisie
await strona.click('label:has(#animowane-tlo)');
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);
sprawdz(await strona.isHidden("#tlo"), "wyłączenie „Animowane tło” nie chowa tła");
await strona.click('label:has(#animowane-tlo)');
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);
sprawdz(await strona.isVisible("#tlo"), "włączenie „Animowane tło” nie przywraca tła");
sprawdz((await strona.textContent("#komunikat")) === "Zapisano." && (await strona.isHidden("#pytanie-restart")), "zmiana bez wpływu na nagrywanie pyta o restart albo mówi o restarcie");

// Zmiana jakości: pytanie, czy najpierw zapisać klip (ostatnie sekundy z bufora przepadną)
await strona.evaluate(() => (window.__restart = true));
await strona.click('label:has(#animowane-tlo)');
const zapisyPrzed = await strona.evaluate(() => JSON.stringify(window.__zapisane));
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);
sprawdz(await strona.isVisible("#pytanie-restart") && /^Ostatnie \d+ (s|min)/.test(await strona.textContent("#restart-opis")), `zmiana nagrywania nie pyta o zapis klipu: ${JSON.stringify(await strona.evaluate(() => [stan.nagrywa, stan.pauza, $("komunikat").textContent, cfg?.bufor_sekundy, $("restart-opis").textContent]))}`);
await strona.click("#restart-wroc");
sprawdz(await strona.isHidden("#pytanie-restart") && (await strona.evaluate((z) => JSON.stringify(window.__zapisane) === z, zapisyPrzed)), "„Wróć” zapisało ustawienia");
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);
await strona.click("#restart-klip");
await strona.waitForTimeout(150);
sprawdz((await strona.evaluate(() => window.__klipyZeSkrotu)) === 1 && (await strona.evaluate((z) => JSON.stringify(window.__zapisane) !== z, zapisyPrzed)), "„Zapisz klip i zmień” nie zapisało klipu albo ustawień");
sprawdz((await strona.textContent("#komunikat")).includes("od nowa"), "po restarcie pasek nie mówi, że nagrywanie wystartowało od nowa");
await strona.evaluate(() => (window.__restart = false));
await strona.click('label:has(#animowane-tlo)');
await strona.click("#zapisz-ustawienia");
await strona.waitForTimeout(100);

// ---------- Edytor ----------
await strona.click('[data-zakladka="klipy"]');
const klip = { sciezka: new URL("klip.webm", import.meta.url).href, nazwa: "klip.webm", rozmiar: 50e6, czas_ms: Date.now(), pulpit: false };
// Format, rozmiar, kadr i opcje leżą na wierzchu w panelu edytora (układ „Studio”, 1.5.8)
const kliknij = (sel) => strona.click(sel);
// Edytor pamięta zmiany każdego klipu (1.5.6) — testy niżej zaczynają od czystego klipu
const otworzOdNowa = (k) =>
  strona.evaluate((k) => {
    if (odtwarzany) zamknijOdtwarzacz();
    zapomnijEdycje(k.sciezka);
    odtworz(k);
  }, k);
await otworzOdNowa(klip);
await strona.waitForFunction(() => dlugosc > 19 && dzwiek.sciezki.length === 2, null, { timeout: 5000 }).catch(() => {});
const v = (w) => strona.evaluate(w);
sprawdz((await v(() => Math.round(dlugosc))) === 20, "podgląd nie wczytał klipu");
sprawdz((await v(() => dzwiek.sciezki.length)) === 2, "głośność na żywo: nie ma dwóch ścieżek (gra, mikrofon)");
sprawdz(await v(() => $("wideo").muted), "głośność na żywo: wideo nie jest wyciszone (dźwięk grałby podwójnie)");

// Ścieżki dźwięku pod osią czasu: Gra i Mikrofon z wykresem, bez starych suwaków i „Mój głos”
sprawdz((await strona.locator("#sciezki-dzwieku .sciezka").count()) === 2, "nie ma dwóch ścieżek dźwięku (Gra, Mikrofon)");
sprawdz((await strona.locator("#glos-wiersz, #mik-grupa, #z-mikrofonem").count()) === 0, "zostały stare opcje „Głośność” / „Mój głos”");
await strona.waitForFunction(() => sciezkiGlosu.every((s) => s.fala), null, { timeout: 3000 }).catch(() => {});
sprawdz(await v(() => sciezkiGlosu.every((s) => s.fala && s.fala.length === KUBELKI_FALI)), "ścieżki nie dostały wykresu głośności");
// Wykres jest narysowany: w cichej części klipu pusto, w głośnej są słupki
const narysowane = await v(() => {
  const c = sciezkiGlosu[0].plotno;
  const g = c.getContext("2d");
  const ile = (od, doo) => {
    const d = g.getImageData(Math.floor(c.width * od), 0, Math.max(1, Math.floor(c.width * (doo - od))), c.height).data;
    let n = 0;
    for (let i = 3; i < d.length; i += 4) if (d[i]) n++;
    return n;
  };
  return [ile(0.02, 0.2), ile(0.6, 0.95)];
});
sprawdz(narysowane[0] === 0 && narysowane[1] > 50, `wykres głośności nie pokazuje, gdzie jest dźwięk: ${narysowane}`);
// Wykres leży dokładnie pod osią czasu
let [osR, falaR] = [await strona.locator("#os").boundingBox(), await strona.locator(".fala").first().boundingBox()];
sprawdz(Math.abs(osR.x - falaR.x) < 1.5 && Math.abs(osR.width - falaR.width) < 1.5, `ścieżka dźwięku nie leży pod osią czasu: ${JSON.stringify([osR, falaR])}`);

// Edytor zawsze zaczyna z głosem (ustawienia „Edytor zaczyna od” już nie ma); mikrofon wycisza przycisk przy ścieżce
sprawdz(await v(() => sciezkiGlosu[1].glosnosc === 1 && !sciezkiGlosu[1].el.classList.contains("wyciszona")), "edytor nie zaczyna z włączonym mikrofonem");
await strona.locator(".sciezka .wycisz").nth(1).click();
sprawdz(await v(() => sciezkiGlosu[1].glosnosc === 0 && sciezkiGlosu[1].el.classList.contains("wyciszona")), "przycisk przy ścieżce nie wycisza mikrofonu");
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz bez mojego głosu", "wyciszony mikrofon nie daje „Zapisz bez mojego głosu”");
await strona.locator(".sciezka .wycisz").nth(1).click();
sprawdz(await v(() => sciezkiGlosu[1].glosnosc === 1), "przycisk przy ścieżce nie włącza mikrofonu");

// Przeciągnięcie w dół = ciszej, i słychać to od razu. Linia rusza ze swojego miejsca (100%), nawet gdy
// złapano ścieżkę przy samej górze — dawniej skakała pod kursor, czyli tutaj na prawie 200%
// (odciszenie mikrofonu chowa wiersz zapisu, więc ścieżki mierzymy od nowa, gdy układ się uspokoi)
await strona.waitForTimeout(200);
falaR = await strona.locator(".fala").first().boundingBox();
const [zlapX, zlapY] = [falaR.x + falaR.width / 2, falaR.y + 4];
await strona.mouse.move(zlapX, zlapY);
await strona.mouse.down();
await strona.mouse.move(zlapX, zlapY + 3);
sprawdz((await v(() => sciezkiGlosu[0].glosnosc)) === 1, `złapanie ścieżki z dala od linii zmienia głośność skokiem: ${await v(() => sciezkiGlosu[0].glosnosc)}`);
// Ćwierć wysokości pola w dół = o 50% ciszej
await strona.mouse.move(zlapX, zlapY + 3 + falaR.height / 4, { steps: 4 });
await strona.mouse.up();
sprawdz((await v(() => sciezkiGlosu[0].glosnosc)) === 0.5, `przeciągnięcie linii głośności: ${await v(() => sciezkiGlosu[0].glosnosc)} zamiast 0.5`);
sprawdz((await strona.locator(".fala-procent").first().textContent()) === "50%", "linia głośności nie pokazuje procentu");

// Wykres nie rośnie razem z linią: głośność zmienia głównie jasność słupków, a wysokość tylko odrobinę
const wykresPrzy = (g) =>
  strona.evaluate((g) => {
    const s = sciezkiGlosu[0];
    ustawGlosnosc(s, g);
    const c = s.plotno;
    const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
    let [szczyt, jasnosc] = [c.height, 0];
    for (let y = 0; y < c.height; y++) {
      for (let x = 0; x < c.width; x++) {
        const a = d[(y * c.width + x) * 4 + 3];
        if (a) {
          szczyt = Math.min(szczyt, y);
          jasnosc = Math.max(jasnosc, a);
        }
      }
    }
    return { wys: (c.height - szczyt) / c.height, jasnosc: jasnosc / 255 };
  }, g);
const [w0, w100, w200] = [await wykresPrzy(0), await wykresPrzy(1), await wykresPrzy(2)];
sprawdz(w0.wys > 0.4 && w200.wys < 0.8 && w200.wys - w0.wys < 0.2, `wykres dalej rośnie z głośnością: ${JSON.stringify([w0, w100, w200])}`);
sprawdz(w0.wys < w100.wys && w100.wys < w200.wys, `wykres nie rusza się ani odrobinę przy zmianie głośności: ${JSON.stringify([w0, w100, w200])}`);
sprawdz(w0.jasnosc < w100.jasnosc - 0.2 && w100.jasnosc < w200.jasnosc - 0.2, `głośność nie zmienia jasności wykresu: ${JSON.stringify([w0, w100, w200])}`);
// Etykieta z procentem nie przeskakuje: przy sąsiednich wartościach przesuwa się najwyżej o kilka pikseli
const etykietaY = async (g) => {
  await strona.evaluate((g) => ustawGlosnosc(sciezkiGlosu[0], g), g);
  return (await strona.locator(".fala-procent").first().boundingBox()).y;
};
let poprzedniaY = await etykietaY(0);
let najwiekszySkok = 0;
for (let g = 0.05; g <= 2.001; g += 0.05) {
  const y = await etykietaY(g);
  najwiekszySkok = Math.max(najwiekszySkok, Math.abs(y - poprzedniaY));
  poprzedniaY = y;
}
sprawdz(najwiekszySkok <= 1.5, `etykieta głośności przeskakuje o ${najwiekszySkok} px między sąsiednimi wartościami`);
const [etykieta0, etykieta200] = [await etykietaY(0), await etykietaY(2)];
sprawdz(etykieta200 >= falaR.y && etykieta0 + 18 <= falaR.y + falaR.height + 0.5, `etykieta głośności wychodzi poza ścieżkę: ${JSON.stringify([etykieta0, etykieta200, falaR])}`);
await v(() => ustawGlosnosc(sciezkiGlosu[0], 0.5));
// Wyciszenie mikrofonu przyciskiem przy ścieżce
await strona.locator(".sciezka .wycisz").nth(1).click();
await strona.waitForTimeout(200);
const wzmocnienia = await v(() => dzwiek.sciezki.map((s) => Math.round(s.g.gain.value * 100) / 100));
sprawdz(wzmocnienia[0] === 0.5 && wzmocnienia[1] === 0, `głośność na żywo nie działa: ${JSON.stringify(wzmocnienia)}`);
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz z nową głośnością", "przycisk zapisu nie reaguje na zmianę głośności");
await zrzut("3b-sciezki");
// Strzałki na ścieżce, powrót do 100% dwuklikiem, odciszenie przywraca poprzednią głośność
await strona.locator(".fala").first().focus();
await strona.keyboard.press("ArrowUp");
sprawdz((await v(() => sciezkiGlosu[0].glosnosc)) === 0.55, "strzałka w górę na ścieżce nie podgłaśnia o 5%");
await strona.locator(".fala").first().dblclick();
sprawdz((await v(() => sciezkiGlosu[0].glosnosc)) === 1, "dwuklik nie przywraca 100%");
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz bez mojego głosu", "po powrocie gry do 100% przycisk nie mówi „Zapisz bez mojego głosu”");
await strona.locator(".sciezka .wycisz").nth(1).click();
sprawdz(await v(() => sciezkiGlosu[1].glosnosc === 1), "odciszenie mikrofonu nie przywraca głośności");
// Kliknięcie w ścieżkę (bez przeciągania) przewija klip
await strona.mouse.click(falaR.x + falaR.width / 2, falaR.y + falaR.height / 2);
await strona.waitForTimeout(100);
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - 10) < 0.3, "kliknięcie w ścieżkę dźwięku nie przewija klipu");
sprawdz(await v(() => sciezkiGlosu[0].glosnosc === 1), "samo kliknięcie w ścieżkę zmieniło głośność");

// Dźwięk idzie za obrazem
await v(() => $("wideo").play());
await strona.waitForTimeout(700);
const rozjazd = await v(() => Math.abs(dzwiek.sciezki[0].a.currentTime - $("wideo").currentTime));
sprawdz(rozjazd < 0.15, `dźwięk rozjeżdża się z obrazem o ${rozjazd.toFixed(2)} s`);
sprawdz(await v(() => !dzwiek.sciezki[0].a.paused), "ścieżka dźwięku nie gra razem z obrazem");
await v(() => $("wideo").pause());
await strona.waitForTimeout(100);
sprawdz(await v(() => dzwiek.sciezki.every((s) => s.a.paused)), "dźwięk gra dalej po pauzie");

// Strzałki: ±5 s, przecinek / kropka: jedna klatka
await v(() => ($("wideo").currentTime = 2));
await strona.waitForTimeout(100);
await strona.keyboard.press("ArrowRight");
await strona.waitForTimeout(100);
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - 7) < 0.1, "strzałka w prawo nie przewija o 5 s");
await strona.keyboard.press("ArrowLeft");
await strona.waitForTimeout(100);
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - 2) < 0.1, "strzałka w lewo nie cofa o 5 s");
const t0 = await v(() => $("wideo").currentTime);
await strona.keyboard.press(".");
await strona.waitForTimeout(100);
const t1 = await v(() => $("wideo").currentTime);
sprawdz(t1 - t0 > 0.005 && t1 - t0 < 0.03, `kropka nie przesuwa o jedną klatkę (${(t1 - t0).toFixed(3)} s)`);
await strona.keyboard.press(",");
await strona.waitForTimeout(100);
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - t0) < 0.02, "przecinek nie cofa o jedną klatkę");

// Ctrl+Z / Ctrl+Y: jeden krok wstecz i z powrotem
await v(() => przesun("koniec", 12));
await strona.waitForTimeout(450);
await strona.keyboard.press("Control+z");
sprawdz(Math.abs((await v(() => zakres.koniec)) - 20) < 0.1, `Ctrl+Z nie cofa zaznaczenia: ${await v(() => zakres.koniec)}`);
await strona.keyboard.press("Control+y");
sprawdz(Math.abs((await v(() => zakres.koniec)) - 12) < 0.1, `Ctrl+Y nie ponawia zaznaczenia: ${await v(() => zakres.koniec)}`);
await v(() => przesun("koniec", 20));
await strona.waitForTimeout(450);

// „Zachowaj oryginał”: domyślnie wyłączone — przycięta wersja zastępuje oryginał
await v(() => przesun("koniec", 12));
sprawdz(await v(() => !$("zachowaj-wiersz").hidden && !$("opcje-rozwijane").hidden), "nie widać „Zachowaj oryginał” przy zmianie");
sprawdz(!(await strona.isChecked("#zachowaj")), "„Zachowaj oryginał” jest domyślnie zaznaczone");
sprawdz((await strona.locator("#zastap").count()) === 0, "został stary przełącznik „Zastąp oryginał”");
await strona.click("#eksportuj");
await strona.waitForTimeout(200);
let zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(zl?.zastap === true && zl?.format === "mp4", `domyślny zapis nie zastępuje oryginału: ${JSON.stringify(zl)}`);
await otworzOdNowa(klip);
await strona.waitForFunction(() => dlugosc > 19, null, { timeout: 5000 }).catch(() => {});
// Ten sam klip otwarty drugi raz: długość jest znana od razu, ale wczytanie pliku zeruje zaznaczenie — czekamy na nie
await strona.waitForTimeout(500);
await v(() => przesun("koniec", 12));
await kliknij("#zachowaj-wiersz");
await strona.click("#eksportuj");
await strona.waitForTimeout(200);
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(zl?.zastap === false, "„Zachowaj oryginał” nie zostawia oryginału");
// Przeciąganie zmienionego klipu (np. na Discorda): ta sama wersja zapisana wyżej idzie bez nowego eksportu…
const ileZlecen = () => v(() => (window.__zlecenia || []).length);
let przedPrzeciaganiem = await ileZlecen();
await v(() => plikDoPrzeciagniecia());
sprawdz((await ileZlecen()) === przedPrzeciaganiem, "przeciąganie zapisuje drugi raz wersję, która jest już w bibliotece");
// …a nowa wersja powstaje tylko w folderze do przeciągania, nie w bibliotece (majk: „automatycznie zapisuje mi go na dysk”)
await v(() => (ostatniEksport = null));
const wynikPrzed = await v(() => $("wynik").hidden);
await v(() => plikDoPrzeciagniecia());
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz((await ileZlecen()) === przedPrzeciaganiem + 1 && zl?.do_przeciagniecia === true && zl?.zastap === false, `przeciąganie nie prosi o plik tymczasowy: ${JSON.stringify(zl)}`);
sprawdz((await v(() => $("wynik").hidden)) === wynikPrzed, "przeciąganie pokazuje kartę zapisanego klipu");
await v(() => plikDoPrzeciagniecia());
sprawdz((await ileZlecen()) === przedPrzeciaganiem + 1, "każde przeciągnięcie tej samej wersji robi nowy plik");

// Kadrowanie: C włącza ramkę, uchwyt zmienia rozmiar, proporcje 9:16 działają
await strona.keyboard.press("c");
await strona.waitForTimeout(100);
sprawdz(await strona.isVisible("#kadr"), "C nie włącza kadrowania");
const przed = await v(() => ({ ...kadr }));
const u = await strona.locator('.kadr-uchwyt[data-u="se"]').boundingBox();
if (u) {
  await strona.mouse.move(u.x + u.width / 2, u.y + u.height / 2);
  await strona.mouse.down();
  await strona.mouse.move(u.x - 60, u.y - 40, { steps: 5 });
  await strona.mouse.up();
}
const po = await v(() => ({ ...kadr }));
sprawdz(po.szer < przed.szer && po.wys < przed.wys, `przeciągnięcie uchwytu nie zmniejsza kadru: ${JSON.stringify([przed, po])}`);
const srodek = await strona.locator("#kadr").boundingBox();
if (srodek) {
  await strona.mouse.move(srodek.x + srodek.width / 2, srodek.y + srodek.height / 2);
  await strona.mouse.down();
  await strona.mouse.move(srodek.x + srodek.width / 2 + 30, srodek.y + srodek.height / 2 + 10, { steps: 5 });
  await strona.mouse.up();
}
const przesuniety = await v(() => ({ ...kadr }));
sprawdz(przesuniety.x > po.x && Math.abs(przesuniety.szer - po.szer) < 0.5, "przeciągnięcie środka nie przesuwa kadru");
await kliknij('[data-proporcje="0.5625"]');
const pion = await v(() => kadr.szer / kadr.wys);
sprawdz(Math.abs(pion - 0.5625) < 0.01, `proporcje 9:16 nie działają (${pion.toFixed(3)})`);
await zrzut("4-kadr");
await strona.click("#eksportuj");
await strona.waitForTimeout(200);
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(zl?.kadr && zl.kadr.szer > 0 && zl.kadr.x + zl.kadr.szer <= 192 && zl.kadr.y + zl.kadr.wys <= 108, `zlecenie bez poprawnego kadru: ${JSON.stringify(zl?.kadr)}`);
await kliknij("#kadr-usun");

// GIF: najwyżej 15 s, krótszy dowolnie, zapętlony, bez dźwięku, nie zastępuje klipu
await v(() => przesun("koniec", 20) || przesun("start", 0));
await kliknij('[data-format="gif"]');
let z = await v(() => zakres);
sprawdz(z.koniec - z.start <= 15.001 && z.koniec - z.start > 14.9, `GIF nie przycina zaznaczenia do 15 s: ${JSON.stringify(z)}`);
await v(() => przesun("koniec", 20));
z = await v(() => zakres);
sprawdz(z.koniec - z.start <= 15.001, "uchwytem da się zaznaczyć GIF dłuższy niż 15 s");
await v(() => przesun("koniec", zakres.start + 4));
z = await v(() => zakres);
sprawdz(Math.abs(z.koniec - z.start - 4) < 0.01, "nie da się zrobić krótszego GIF-a");
sprawdz(await strona.isHidden("#sciezki-dzwieku"), "GIF pokazuje ścieżki dźwięku (GIF nie ma dźwięku)");
sprawdz(await v(() => $("zachowaj-wiersz").hidden), "GIF pokazuje „Zachowaj oryginał”");
const rozmiaryGif = await strona.locator("#rozmiary .segment").allTextContents();
sprawdz(rozmiaryGif.join("|") === "Bez limitu|Do 10 MB (Discord)", `GIF: zły wybór rozmiaru ${rozmiaryGif}`);
await kliknij('#rozmiary .segment:has-text("Do 10 MB")');
await strona.click("#eksportuj");
await strona.waitForTimeout(300);
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(zl?.format === "gif" && zl.zastap === false && zl.rozmiar_mb === 10 && zl.glosnosci.length === 0, `zlecenie GIF: ${JSON.stringify(zl)}`);
sprawdz(await strona.isHidden("#wynik-otworz"), "„Otwórz” przy GIF-ie (podgląd go nie odtworzy)");
await zrzut("5-gif");

// Edytor: przycisk odtwarzania na środku paska sterowania
{
  const [g, st] = await v(() => [$("graj").getBoundingClientRect(), document.querySelector(".sterowanie").getBoundingClientRect()]);
  const srodek = g.left + g.width / 2 - (st.left + st.width / 2);
  sprawdz(Math.abs(srodek) < 3, `przycisk odtwarzania nie stoi na środku (o ${srodek} px)`);
}
// Edytor: czas przy osi — aktualny po lewej, długość klipu po prawej
{
  const [os, teraz, calosc, czas] = await v(() => [$("os"), $("czas-teraz"), $("czas-calosc"), $("czas")].map((e) => e.getBoundingClientRect().toJSON()));
  sprawdz(teraz.width > 0 && teraz.right <= os.left && calosc.width > 0 && calosc.left >= os.right && czas.width === 0, `czas nie stoi przy osi: ${JSON.stringify({ os, teraz, calosc, czas })}`);
}
// Pełny ekran: przyciemnienie pod sterowaniem
await v(() => $("okno-odtwarzacza").classList.add("pelny"));
const fade = await v(() => getComputedStyle($("okno-odtwarzacza"), "::after").backgroundImage);
sprawdz(fade.includes("gradient"), "brak przyciemnienia pod sterowaniem w pełnym ekranie");
// W pełnym ekranie kadrowanie znika (wraca po wyjściu), tak samo ścieżki dźwięku
await v(() => {
  formatZapisu = "mp4";
  kadr = kadrNaSrodku();
  kadrowanie = true;
  ulozKadr();
  odswiezEdytor();
});
sprawdz((await strona.isHidden("#kadr")) && (await strona.isHidden("#kadruj")) && (await strona.isHidden("#sciezki-dzwieku")), "w pełnym ekranie widać kadrowanie albo ścieżki dźwięku");
{
  // Przycisk pełnego ekranu na samym końcu po prawej, za osią czasu
  const [os, pe] = await v(() => [$("os").getBoundingClientRect().right, $("pelny-ekran").getBoundingClientRect().left]);
  sprawdz(pe >= os, `w pełnym ekranie przycisk pełnego ekranu nie jest po prawej od osi (${pe} < ${os})`);
}
await zrzut("6-pelny");
await v(() => $("okno-odtwarzacza").classList.remove("pelny"));
sprawdz((await strona.isVisible("#kadr")) && (await strona.isVisible("#sciezki-dzwieku")), "po wyjściu z pełnego ekranu kadr albo ścieżki nie wracają");
await kliknij("#kadr-usun");

// Licznik klatek
await strona.keyboard.press("Control+Shift+D");
await strona.waitForTimeout(1200);
sprawdz(!(await strona.isHidden("#licznik-klatek")), "Ctrl+Shift+D nie pokazuje licznika klatek");
await strona.keyboard.press("Control+Shift+D");

// Zamknięcie podglądu zatrzymuje dźwięk i zdejmuje wyciszenie
await v(() => zamknijOdtwarzacz());
sprawdz(await v(() => dzwiek.sciezki.length === 0 && !$("wideo").muted), "zamknięcie podglądu nie sprząta dźwięku na żywo");

// Kopiuj: plik klipu idzie do schowka (Ctrl+V w Discordzie)
await otworzOdNowa(klip);
await strona.waitForTimeout(300);
await strona.click("#odtw-kopiuj");
await strona.waitForTimeout(100);
sprawdz((await v(() => window.__skopiowane)) === klip.sciezka, "„Kopiuj” nie kopiuje klipu do schowka");

// Klip z dźwiękiem gry osobno: Gra / Discord i reszta / Mikrofon, każdą wycisza się osobno
await v(() => zamknijOdtwarzacz());
await v(() => (window.__info = { sciezki_audio: 4, nazwy_sciezek: ["Wszystko razem", "Gra", "Discord i reszta", "Mikrofon"] }));
await otworzOdNowa(klip);
await strona.waitForFunction(() => dzwiek.sciezki.length === 3, null, { timeout: 5000 }).catch(() => {});
const nazwy = await strona.locator("#sciezki-dzwieku .sciezka-opis span").allTextContents();
sprawdz(nazwy.join("|") === "Gra|Discord i reszta|Mikrofon", `złe ścieżki przy trzech źródłach: ${nazwy}`);
sprawdz((await v(() => dzwiek.sciezki.length)) === 3, "głośność na żywo: nie ma trzech ścieżek");
await strona.locator(".sciezka .wycisz").nth(1).click();
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz bez Discorda i reszty", `wyciszony Discord: przycisk „${await strona.textContent("#eksportuj")}”`);
await strona.click("#eksportuj");
await strona.waitForTimeout(200);
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(JSON.stringify(zl?.glosnosci) === "[1,0,1]", `zlecenie bez Discorda: ${JSON.stringify(zl?.glosnosci)}`);
// Starszy plik bez nazw ścieżek dostaje domyślne
await v(() => zamknijOdtwarzacz());
await v(() => (window.__info = { sciezki_audio: 4, nazwy_sciezek: [] }));
await otworzOdNowa(klip);
await strona.waitForTimeout(300);
const domyslne = await strona.locator("#sciezki-dzwieku .sciezka-opis span").allTextContents();
sprawdz(domyslne.join("|") === "Gra|Discord i reszta|Mikrofon", `domyślne nazwy ścieżek: ${domyslne}`);
await v(() => zamknijOdtwarzacz());

// Znaczniki filmu: kreski na osi, kliknięcie skacze, [ i ] do poprzedniego / następnego
await v(() => (window.__info = { znaczniki: [5, 12.5] }));
await otworzOdNowa(klip);
await strona.waitForFunction(() => document.querySelectorAll("#os .os-znacznik").length === 2, null, { timeout: 3000 }).catch(() => {});
sprawdz((await strona.locator("#os .os-znacznik").count()) === 2, "nie ma dwóch znaczników na osi czasu");
await strona.locator("#os .os-znacznik").nth(1).click();
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - 12.5) < 0.05, "kliknięcie znacznika nie skacze do niego");
await strona.locator("#wideo").focus().catch(() => {});
await v(() => document.activeElement.blur());
await strona.keyboard.press("[");
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - 5) < 0.05, "[ nie skacze do poprzedniego znacznika");
await strona.keyboard.press("]");
sprawdz(Math.abs((await v(() => $("wideo").currentTime)) - 12.5) < 0.05, "] nie skacze do następnego znacznika");
await zrzut("7-znaczniki");
await v(() => zamknijOdtwarzacz());
await v(() => (window.__info = {}));
// Klip bez znaczników nie ma kresek (stare kreski znikają)
await otworzOdNowa(klip);
await strona.waitForTimeout(300);
sprawdz((await strona.locator("#os .os-znacznik").count()) === 0, "kreski znaczników zostały po poprzednim filmie");
await v(() => zamknijOdtwarzacz());
sprawdz((await v(() => $("skrot-znacznika").dataset.wartosc)) === "Alt+F8", "w ustawieniach nie ma domyślnego skrótu znacznika Alt+F8");

// Okienko edytora nie mruga paskiem przewijania (1.5.4). Przy niektórych wysokościach okna pasek pojawiał się
// i znikał w kółko: z paskiem węższe wideo mieści się bez przewijania, bez paska szersze już nie — a całe
// okienko skakało w bok o szerokość paska. Szukamy wysokości na granicy przewijania i patrzymy przez 12 klatek.
await otworzOdNowa(klip);
await strona.waitForTimeout(300);
await kliknij('[data-format="webp"]');
const mruga = [];
for (const [szer, od, doo] of [[1860, 1040, 1090], [1200, 996, 1046], [960, 860, 910]]) {
  for (let wys = od; wys <= doo; wys += 2) {
    await strona.setViewportSize({ width: szer, height: wys });
    const szerokosci = await strona.evaluate(() => new Promise((gotowe) => {
      const okno = document.querySelector(".okno-odtwarzacza");
      const widziane = new Set();
      let n = 0;
      const krok = () => {
        widziane.add(okno.clientWidth);
        if (++n < 12) requestAnimationFrame(krok);
        else gotowe([...widziane]);
      };
      requestAnimationFrame(krok);
    }));
    if (szerokosci.length > 1) mruga.push(`${szer}×${wys}: ${szerokosci.join("/")} px`);
  }
}
sprawdz(mruga.length === 0, `okienko edytora mruga paskiem przewijania i skacze w bok: ${mruga.join(", ")}`);
await v(() => zamknijOdtwarzacz());
await strona.setViewportSize({ width: 1200, height: 800 });

// Zmiany klipu zostają po wyjściu z edytora i wracają przy następnym otwarciu tego klipu (1.5.6)
const zapamietane = () => v(() => JSON.parse(localStorage.getItem("clipeon.edycje") || "{}"));
// Długość bywa znana z opisu pliku (info_klipu), zanim odtwarzacz wczyta plik — a wczytanie ustawia zaznaczenie od nowa,
// więc czekamy też na odtwarzacz (readyState ≥ 1), inaczej na wolnym CI przycięcie znikało
const czekajNaKlip = () => strona.waitForFunction(() => dlugosc > 19 && $("wideo").readyState >= 1 && dzwiek.sciezki.length === 2 && infoKlipu !== INFO_DOMYSLNE, null, { timeout: 5000 }).catch(() => {});
await otworzOdNowa(klip);
await czekajNaKlip();
await strona.waitForTimeout(300);
await v(() => {
  przesun("start", 3);
  przesun("koniec", 9);
  ustawGlosnosc(sciezkiGlosu[1], 0);
  ustawGlosnosc(sciezkiGlosu[0], 1.5);
});
await strona.keyboard.press("c");
await kliknij('[data-proporcje="0.5625"]');
await kliknij('#rozmiary .segment:has-text("10 MB")');
await kliknij("#zachowaj-wiersz");
const kadrPrzed = await v(() => ({ ...kadr }));
await v(() => zamknijOdtwarzacz());
let pamiec = (await zapamietane())[klip.sciezka];
sprawdz(pamiec && pamiec.plik === klip.rozmiar && pamiec.zakres?.length === 2 && JSON.stringify(pamiec.glosnosci) === "[1.5,0]" && pamiec.mb === 10 && pamiec.zachowaj === true && pamiec.kadr?.proporcje === 0.5625,
  `zmiany klipu nie są zapamiętane po wyjściu z edytora: ${JSON.stringify(pamiec)}`);
await strona.evaluate((k) => odtworz(k), klip);
await czekajNaKlip();
await strona.waitForTimeout(500);
const wrocilo = await v(() => ({ zakres: { ...zakres }, g: glosnosci(), kadr: kadr && { ...kadr }, proporcjeKadru, rozmiarDocelowy, zachowaj: $("zachowaj").checked, t: $("wideo").currentTime }));
sprawdz(Math.abs(wrocilo.zakres.start - 3) < 0.01 && Math.abs(wrocilo.zakres.koniec - 9) < 0.01, `zaznaczenie nie wraca: ${JSON.stringify(wrocilo.zakres)}`);
sprawdz(wrocilo.t >= 2.99 && wrocilo.t <= 9, `odtwarzanie nie zaczyna się w zaznaczeniu: ${wrocilo.t}`);
sprawdz(JSON.stringify(wrocilo.g) === "[1.5,0]", `głośności ścieżek nie wracają: ${JSON.stringify(wrocilo.g)}`);
sprawdz(wrocilo.kadr && Math.abs(wrocilo.kadr.x - kadrPrzed.x) < 0.01 && Math.abs(wrocilo.kadr.szer - kadrPrzed.szer) < 0.01 && wrocilo.proporcjeKadru === 0.5625, `kadr nie wraca: ${JSON.stringify([kadrPrzed, wrocilo.kadr])}`);
sprawdz(wrocilo.rozmiarDocelowy === 10 && wrocilo.zachowaj, `rozmiar albo „Zachowaj oryginał” nie wracają: ${JSON.stringify(wrocilo)}`);
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz jako 10 MB", `przycisk zapisu po przywróceniu: „${await strona.textContent("#eksportuj")}”`);
sprawdz(await strona.isVisible(".sciezka.wyciszona"), "wyciszona ścieżka nie jest pokazana jako wyciszona po przywróceniu");
const wzmocnieniaPo = await v(() => dzwiek.sciezki.map((s) => Math.round(s.g.gain.value * 100) / 100));
sprawdz(JSON.stringify(wzmocnieniaPo) === "[1.5,0]", `przywrócona głośność nie gra na żywo: ${JSON.stringify(wzmocnieniaPo)}`);
await zrzut("8-przywrocone-zmiany");
// Cofnięcie wszystkich zmian = klip znika z pamięci
await v(() => {
  zakres = { start: 0, koniec: dlugosc };
  sciezkiGlosu.forEach((s) => ustawGlosnosc(s, 1));
  kadr = null;
  rozmiarDocelowy = null;
  $("zachowaj").checked = false;
  odswiezEdytor();
  zamknijOdtwarzacz();
});
sprawdz(!(klip.sciezka in (await zapamietane())), "klip bez zmian dalej jest w pamięci edycji");
// GIF z zaznaczeniem też wraca
await otworzOdNowa(klip);
await czekajNaKlip();
await strona.waitForTimeout(300);
await kliknij('[data-format="gif"]');
await v(() => przesun("koniec", zakres.start + 5));
await v(() => zamknijOdtwarzacz());
await strona.evaluate((k) => odtworz(k), klip);
await czekajNaKlip();
await strona.waitForTimeout(500);
const gif = await v(() => ({ formatZapisu, dl: zakres.koniec - zakres.start }));
sprawdz(gif.formatZapisu === "gif" && Math.abs(gif.dl - 5) < 0.01, `GIF nie wraca po ponownym otwarciu: ${JSON.stringify(gif)}`);
await v(() => zamknijOdtwarzacz());
// Inny plik pod tą samą nazwą (inny rozmiar) zaczyna od zera, a stare zmiany są zapominane
await strona.evaluate((k) => odtworz(k), { ...klip, rozmiar: 49e6 });
await czekajNaKlip();
await strona.waitForTimeout(300);
sprawdz(await v(() => formatZapisu === "mp4" && !przyciete() && !kadr), "zmiany wracają do innego pliku pod tą samą nazwą");
await v(() => zamknijOdtwarzacz());
sprawdz(!(klip.sciezka in (await zapamietane())), "zmiany innego pliku pod tą samą nazwą nie są zapominane");
// Po „Zastąp oryginał” zmiany są już w pliku — przy następnym otwarciu klip zaczyna od zera
await otworzOdNowa(klip);
await czekajNaKlip();
await strona.waitForTimeout(300);
await v(() => przesun("koniec", 12));
await strona.click("#eksportuj");
await strona.waitForTimeout(300);
sprawdz((await v(() => window.__zlecenia?.at(-1)?.zastap)) === true, "zapis nie zastąpił oryginału");
await v(() => zamknijOdtwarzacz());
sprawdz(!(klip.sciezka in (await zapamietane())), "zmiany zostają w pamięci po zastąpieniu oryginału");
// Usunięcie klipu zapomina jego zmiany
await otworzOdNowa(klip);
await czekajNaKlip();
await v(() => przesun("start", 4));
await v(() => zamknijOdtwarzacz());
sprawdz(klip.sciezka in (await zapamietane()), "przycięcie nie jest zapamiętane");
await v(() => (window.__odpowiedz = true));
await strona.evaluate((k) => usun(k), klip);
await strona.waitForTimeout(100);
await v(() => (window.__odpowiedz = false));
sprawdz(!(klip.sciezka in (await zapamietane())), "usunięcie klipu nie zapomina jego zmian");

// Układ „Studio” (1.5.8): „Zapisz” na dole panelu widać zawsze, bez przewijania — także z trzema ścieżkami dźwięku
await v(() => (window.__info = { sciezki_audio: 4, nazwy_sciezek: ["Wszystko razem", "Gra", "Discord i reszta", "Mikrofon"] }));
for (const [szer, wys] of [[1600, 1000], [1200, 800], [1000, 700]]) {
  await strona.setViewportSize({ width: szer, height: wys });
  await otworzOdNowa(klip);
  await strona.waitForFunction(() => dlugosc > 19 && sciezkiGlosu.length === 3, null, { timeout: 5000 }).catch(() => {});
  await strona.waitForTimeout(300);
  const zapisz = await v(() => {
    const r = $("eksportuj").getBoundingClientRect();
    const o = $("okno-odtwarzacza").getBoundingClientRect();
    return r.top >= o.top && r.bottom <= o.bottom + 0.5 && r.bottom <= innerHeight && r.width > 0;
  });
  sprawdz(zapisz, `${szer}×${wys}: przycisk „Zapisz” jest poza okienkiem edytora`);
  // Panel jest po prawej od obrazu
  const [scena, panel] = [await strona.locator("#scena").boundingBox(), await strona.locator("#studio-panel").boundingBox()];
  sprawdz(panel.x >= scena.x + scena.width - 1, `${szer}×${wys}: panel nie leży po prawej od obrazu: ${JSON.stringify([scena, panel])}`);
  // Oś czasu leży nad wykresami ścieżek (ta sama lewa krawędź i szerokość)
  const [os, fala] = [await strona.locator("#os").boundingBox(), await strona.locator(".fala").first().boundingBox()];
  sprawdz(Math.abs(os.x - fala.x) < 1.5 && Math.abs(os.width - fala.width) < 1.5, `${szer}×${wys}: oś czasu nie leży nad ścieżkami: ${JSON.stringify([os, fala])}`);
  if (szer === 1600) {
    await v(() => ($("dymek").hidden = true));
    await zrzut("9-uklad-studio");
  }
}
await strona.setViewportSize({ width: 1200, height: 800 });
await v(() => (window.__info = {}));
await otworzOdNowa(klip);
await czekajNaKlip();
await strona.waitForTimeout(300);
// Format i kadr leżą w panelu na wierzchu; wybór proporcji bez ramki zaczyna kadrowanie
await strona.click('[data-format="webp"]');
sprawdz((await v(() => formatZapisu)) === "webp", "kliknięcie WEBP w panelu nie zmienia formatu");
// 1.6.2 (zgłoszenie brosky'ego): po zapisie WebP zmiana długości i drugi zapis szły już jako MP4
{
  const przed = await v(() => (window.__zlecenia || []).length);
  await strona.click("#eksportuj");
  await strona.waitForTimeout(400);
  const u = await strona.locator("#uchwyt-koniec").boundingBox();
  await strona.mouse.move(u.x + u.width / 2, u.y + u.height / 2);
  await strona.mouse.down();
  await strona.mouse.move(u.x - 120, u.y + u.height / 2, { steps: 5 });
  await strona.mouse.up();
  await strona.waitForTimeout(200);
  const stan2 = await v(() => ({ format: formatZapisu, zakres: { ...zakres }, przycisk: $("eksportuj").textContent, wylaczony: $("eksportuj").disabled }));
  await strona.click("#eksportuj").catch(() => {});
  await strona.waitForTimeout(400);
  const zl2 = await v(() => (window.__zlecenia || []).slice(-2));
  sprawdz((await v(() => (window.__zlecenia || []).length)) === przed + 2 && zl2.every((z) => z.format === "webp") && zl2[1].koniec < zl2[0].koniec,
    `drugi zapis WebP po zmianie długości: ${JSON.stringify({ stan2, zl2: zl2.map((z) => [z.format, z.start, z.koniec]) })}`);
  await otworzOdNowa(klip);
  await czekajNaKlip();
  await strona.waitForTimeout(300);
  await strona.click('[data-format="webp"]');
}
await strona.click('[data-proporcje="1"]');
sprawdz(await v(() => kadr && kadrowanie && Math.abs(kadr.szer / kadr.wys - 1) < 0.01), "wybór 1:1 w panelu nie zaczyna kadrowania");
await strona.click("#kadr-usun");
sprawdz(await v(() => !kadr && $("kadr-usun").classList.contains("wybrany")), "„Cały obraz” nie usuwa kadru");
// Prędkość podglądu
await strona.click('[data-predkosc="2"]');
sprawdz((await v(() => $("wideo").playbackRate)) === 2, "przycisk 2× nie przyspiesza podglądu");
await strona.click('[data-predkosc="1"]');
// „Cofnij wszystko” wraca do czystego klipu (także ściszenia i rozmycia)
await v(() => {
  przesun("start", 2);
  ustawGlosnosc(sciezkiGlosu[0], 0.4);
  wyciszenia.push({ sciezka: 0, od: 4, koniec: 6, glosnosc: 0 });
  rozmycia.push({ x: 10, y: 10, szer: 40, wys: 30, od: 0, koniec: dlugosc });
  odswiezEdytor();
});
await strona.click("#cofnij-edycje");
// Wybrany WebP zostaje (1.6.2: po „Cofnij wszystko” i zmianie długości zapis szedł jako MP4), zaznaczenie ≤ 15 s
sprawdz(await v(() => !kadr && !wyciszenia.length && !rozmycia.length && formatZapisu === "webp" && sciezkiGlosu.every((s) => s.glosnosc === 1) && zakres.koniec - zakres.start <= ANIMACJA_MAX + 0.01 && !$("cofnij-edycje").disabled),
  `„Cofnij wszystko” nie cofa zmian albo gubi WebP: ${await v(() => JSON.stringify({ formatZapisu, zakres, kadr }))}`);
// Zmiana długości po cofnięciu i zapis — dalej WebP
{
  const przed = await v(() => (window.__zlecenia || []).length);
  await v(() => przesun("koniec", zakres.koniec - 2));
  await strona.click("#eksportuj");
  await strona.waitForFunction((n) => (window.__zlecenia || []).length > n, przed);
  sprawdz((await v(() => window.__zlecenia.at(-1).format)) === "webp", "zapis po „Cofnij wszystko” i zmianie długości nie jest WebP");
  await strona.waitForFunction(() => !eksportTrwa && !$("wynik").hidden);
  await strona.click("#wynik-wroc");
  await strona.click("#cofnij-edycje");
}
// Gdy poza formatem nie ma już czego cofać, kolejne kliknięcie wraca do MP4 i czystego klipu
await strona.click("#cofnij-edycje");
sprawdz(await v(() => !zmiany() && formatZapisu === "mp4" && !przyciete() && $("cofnij-edycje").disabled), `drugie „Cofnij wszystko” nie wraca do MP4: ${await v(() => JSON.stringify({ formatZapisu, zakres, dlugosc, z: zmiany(), ct: $("wideo").currentTime }))}`);

// Ściszanie fragmentu (1.5.8): przeciągnięcie w bok po wykresie ścieżki zaznacza fragment, okienko ma sam suwak
const fala0 = await strona.locator(".fala").first().boundingBox();
const xNa = (t) => fala0.x + (fala0.width * t) / 20;
const yFali = fala0.y + fala0.height / 2;
await strona.mouse.move(xNa(5), yFali);
await strona.mouse.down();
await strona.mouse.move(xNa(5.5), yFali, { steps: 2 });
await strona.mouse.move(xNa(10), yFali, { steps: 6 });
await strona.mouse.up();
// 1.6.0: przeciągnięcie od razu wycisza (bez okienka), kliknięcie w żółte pole otwiera suwak
let ws0 = await v(() => wyciszenia.map((w) => ({ ...w })));
sprawdz(ws0.length === 1 && ws0[0].glosnosc === 0 && Math.abs(ws0[0].od - 5) < 0.2 && Math.abs(ws0[0].koniec - 10) < 0.2, `przeciągnięcie w bok nie wycisza od 5 do 10 s: ${JSON.stringify(ws0)}`);
sprawdz(await strona.isHidden("#okienko-wyciszenia"), "przeciągnięcie w bok otwiera okienko");
sprawdz((await v(() => sciezkiGlosu[0].glosnosc)) === 1, "przeciągnięcie w bok zmieniło głośność całej ścieżki");
await strona.locator(".wyciszenie .wyciszenie-napis").first().click();
sprawdz(await strona.isVisible("#okienko-wyciszenia"), "kliknięcie w żółte pole nie otwiera okienka ściszenia");
sprawdz((await strona.locator("#okienko-wyciszenia button:visible").count()) >= 2, "w okienku ściszenia brakuje przycisków");
sprawdz((await strona.textContent("#wyciszenie-procent")) === "0% · cisza", `okienko nie zaczyna od ciszy: ${await strona.textContent("#wyciszenie-procent")}`);
await strona.locator("#wyciszenie-suwak").fill("30");
sprawdz((await strona.textContent("#wyciszenie-procent")) === "30%", "suwak nie zmienia procentu w okienku");
await v(() => ($("dymek").hidden = true));
await zrzut("11-sciszanie-okienko");
await strona.keyboard.press("Enter");
let ws = await v(() => wyciszenia.map((w) => ({ ...w })));
sprawdz(ws.length === 1 && ws[0].sciezka === 0 && Math.abs(ws[0].od - 5) < 0.2 && Math.abs(ws[0].koniec - 10) < 0.2 && ws[0].glosnosc === 0.3, `Enter nie dodaje ściszenia 30% od 5 do 10 s: ${JSON.stringify(ws)}`);
sprawdz(await strona.isHidden("#okienko-wyciszenia"), "okienko nie znika po zastosowaniu");
const napisPola = await strona.locator(".wyciszenie .wyciszenie-napis").first().textContent();
sprawdz(napisPola === "30%" && !/\p{Extended_Pictographic}/u.test(napisPola), `napis na żółtym polu: „${napisPola}”`);
sprawdz((await strona.locator("#sciezki-dzwieku .sciezka").nth(1).locator(".wyciszenie").count()) === 0, "ściszenie jednej ścieżki widać też na drugiej");
sprawdz(await strona.isVisible("#sekcja-wyciszen"), "w panelu nie ma listy ściszonych fragmentów");
// Na żywo: w ściszonym fragmencie gra 30%, poza nim pełna głośność
sprawdz(await v(() => Math.abs(wzmocnienie(0, 7) - 0.3) < 0.001 && wzmocnienie(0, 2) === 1 && wzmocnienie(1, 7) === 1), "wzmocnienie na żywo nie uwzględnia ściszenia");
await v(() => ($("wideo").currentTime = 6));
await v(() => $("wideo").play().catch(() => {}));
await strona.waitForTimeout(300);
sprawdz(await v(() => dzwiek.sciezki[0].zaplanowane === true), "podgląd nie planuje ściszenia na żywo");
await v(() => $("wideo").pause());
// Brzeg pola da się przeciągnąć
const ucho = await strona.locator(".wyciszenie .ucho.prawe").first().boundingBox();
await strona.mouse.move(ucho.x + ucho.width / 2, ucho.y + ucho.height / 2);
await strona.mouse.down();
await strona.mouse.move(xNa(12), ucho.y + ucho.height / 2, { steps: 5 });
await strona.mouse.up();
ws = await v(() => wyciszenia.map((w) => ({ ...w })));
sprawdz(ws.length === 1 && Math.abs(ws[0].koniec - 12) < 0.3 && Math.abs(ws[0].od - 5) < 0.2, `przeciągnięcie brzegu nie zmienia końca ściszenia: ${JSON.stringify(ws)}`);
await v(() => ($("dymek").hidden = true));
await zrzut("12-sciszony-fragment");
// Kliknięcie pola otwiera okienko z tą samą głośnością; „Na wszystkich ścieżkach” ścisza obie
await strona.locator(".wyciszenie .wyciszenie-napis").first().click();
sprawdz((await strona.isVisible("#okienko-wyciszenia")) && (await v(() => $("wyciszenie-suwak").value)) === "30", "kliknięcie żółtego pola nie otwiera okienka z jego głośnością");
await strona.click("#wyciszenie-wszystkie");
ws = await v(() => wyciszenia.map((w) => ({ ...w })));
sprawdz(ws.length === 1 && ws[0].sciezka === null && (await strona.locator("#sciezki-dzwieku .wyciszenie").count()) === 2, `„Na wszystkich ścieżkach” nie ścisza obu ścieżek: ${JSON.stringify(ws)}`);
sprawdz((await v(() => Math.abs(wzmocnienie(1, 7) - 0.3) < 0.001)), "„Na wszystkich” nie ścisza drugiej ścieżki na żywo");
// Zapis: ściszenie trafia do zlecenia (z „Zachowaj oryginał”, żeby klip został otwarty z tymi zmianami)
await v(() => {
  window.__zlecenia = [];
  $("zachowaj").checked = true;
  odswiezEdytor();
});
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz ze ściszeniem", `przycisk zapisu przy samym ściszeniu: „${await strona.textContent("#eksportuj")}”`);
await strona.click("#eksportuj");
await strona.waitForTimeout(300);
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(zl?.wyciszenia?.length === 1 && zl.wyciszenia[0].sciezka === null && zl.wyciszenia[0].glosnosc === 0.3 && Math.abs(zl.wyciszenia[0].od - 5) < 0.2, `zlecenie bez ściszenia: ${JSON.stringify(zl)}`);
// ✕ usuwa ściszenie
await v(() => {
  $("wynik").hidden = true;
  odswiezEdytor();
});
await strona.locator(".wyciszenie .wyciszenie-x").first().click();
sprawdz((await v(() => wyciszenia.length)) === 0 && (await strona.locator(".wyciszenie").count()) === 0, "✕ nie usuwa ściszenia");
// Klik — klik (1.6.0): pierwsze kliknięcie stawia kreskę, drugie tworzy wyciszony kawałek; może ich być kilka
{
  const fala1 = await strona.locator(".fala").nth(1).boundingBox();
  const x1 = (t) => fala1.x + (fala1.width * t) / 20;
  const y1 = fala1.y + fala1.height / 2;
  await strona.mouse.click(x1(2), y1);
  sprawdz((await strona.locator(".fala").nth(1).locator(".kreska-wyciszenia").count()) === 1, "pierwsze kliknięcie w wykres nie stawia kreski");
  await zrzut("15-kreska-wyciszenia");
  await strona.mouse.click(x1(4), y1);
  let w = await v(() => wyciszenia.map((w) => ({ ...w })));
  sprawdz(w.length === 1 && w[0].sciezka === 1 && w[0].glosnosc === 0 && Math.abs(w[0].od - 2) < 0.2 && Math.abs(w[0].koniec - 4) < 0.2, `klik — klik nie wycisza od 2 do 4 s: ${JSON.stringify(w)}`);
  sprawdz((await strona.locator(".kreska-wyciszenia").count()) === 0, "kreska zostaje po drugim kliknięciu");
  // Drugi kawałek tej samej ścieżki
  await strona.mouse.click(x1(12), y1);
  await strona.mouse.click(x1(15), y1);
  sprawdz((await v(() => wyciszenia.length)) === 2, "nie da się zrobić drugiego wyciszenia");
  await v(() => ($("dymek").hidden = true));
  await zrzut("16-dwa-wyciszenia");
  // Przypadkowa kreska: prawy przycisk → „Usuń”
  await strona.mouse.click(x1(8), y1);
  const kr = await strona.locator(".kreska-wyciszenia").boundingBox();
  await strona.mouse.click(kr.x + kr.width / 2, kr.y + kr.height / 2, { button: "right" });
  sprawdz(await strona.isVisible('#menu button:has-text("Usuń")'), "prawy przycisk na kresce nie pokazuje „Usuń”");
  await strona.click('#menu button:has-text("Usuń")');
  sprawdz((await strona.locator(".kreska-wyciszenia").count()) === 0 && (await v(() => wyciszenia.length)) === 2, "„Usuń” nie usuwa samej kreski");
  // Prawy przycisk na żółtym polu → „Usuń”
  await strona.locator(".fala").nth(1).locator(".wyciszenie").first().click({ button: "right", position: { x: 4, y: 30 } });
  await strona.click('#menu button:has-text("Usuń")');
  sprawdz((await v(() => wyciszenia.length)) === 1, "„Usuń” z prawego przycisku nie usuwa wyciszenia");
  // Esc też chowa kreskę
  await strona.mouse.click(x1(8), y1);
  await strona.keyboard.press("Escape");
  sprawdz((await strona.locator(".kreska-wyciszenia").count()) === 0 && !(await strona.isHidden("#odtwarzacz")), "Esc nie chowa kreski albo zamyka edytor");
  await v(() => {
    wyciszenia = [];
    odswiezEdytor();
  });
}
// Pionowe przeciągnięcie dalej zmienia głośność całej ścieżki
await strona.mouse.move(xNa(3), yFali);
await strona.mouse.down();
await strona.mouse.move(xNa(3), yFali - 12, { steps: 4 });
await strona.mouse.up();
sprawdz((await v(() => sciezkiGlosu[0].glosnosc)) > 1, "przeciągnięcie w górę nie podgłaśnia ścieżki");

sprawdz((await v(() => wyciszenia.length)) === 0 && (await strona.isHidden("#okienko-wyciszenia")), "przeciągnięcie w górę otworzyło ściszanie");

// Rozmycie prostokątem (1.5.8): B włącza rysowanie, prostokąt na obrazie, sekundy na białym pasku pod osią
await strona.click("#cofnij-edycje");
await strona.keyboard.press("b");
sprawdz(await v(() => rozmywanie && $("rozmyj").getAttribute("aria-pressed") === "true"), "B nie włącza rozmywania");
sprawdz(await strona.isVisible("#podpowiedz-rozmycia"), "brak podpowiedzi „Zaznacz, co rozmyć”");
const obraz = await v(() => {
  const p = prostokatObrazu();
  const r = $("scena").getBoundingClientRect();
  return { x: r.left + p.x, y: r.top + p.y, w: p.szer, h: p.wys };
});
await strona.mouse.move(obraz.x + obraz.w * 0.2, obraz.y + obraz.h * 0.2);
await strona.mouse.down();
await strona.mouse.move(obraz.x + obraz.w * 0.35, obraz.y + obraz.h * 0.4, { steps: 3 });
await strona.mouse.move(obraz.x + obraz.w * 0.5, obraz.y + obraz.h * 0.6, { steps: 3 });
await strona.mouse.up();
let rz = await v(() => rozmycia.map((r) => ({ ...r })));
sprawdz(rz.length === 1 && Math.abs(rz[0].x / 192 - 0.2) < 0.05 && Math.abs(rz[0].szer / 192 - 0.3) < 0.05 && Math.abs(rz[0].y / 108 - 0.2) < 0.05 && rz[0].od === 0 && Math.abs(rz[0].koniec - 20) < 0.1,
  `narysowany prostokąt rozmycia: ${JSON.stringify(rz)}`);
sprawdz(await v(() => getComputedStyle(document.querySelector(".rozmycie")).backdropFilter.includes("blur")), "podgląd rozmycia nie rozmywa");
// Rozmycie jest tylko w ramce (brosky 1.5.8): efekt nie wychodzi poza zaznaczony prostokąt
await strona.waitForTimeout(150);
const [efektR, ramkaR] = await v(() => [".rozmycie", ".rozmycie-ramka"].map((s) => {
  const r = document.querySelector(s).getBoundingClientRect();
  return { x: r.x, y: r.y, width: r.width, height: r.height };
}));
sprawdz(["x", "y", "width", "height"].every((k) => Math.abs(efektR[k] - ramkaR[k]) < 0.5), `rozmycie wychodzi poza ramkę: ${JSON.stringify([efektR, ramkaR])}`);
sprawdz((await strona.locator("#pasy-rozmyc .pas-rozmycia").count()) === 1 && (await strona.isVisible("#pasy-rozmyc")), "brak białego paska sekund rozmycia pod osią");
// Lewy brzeg paska → od 5 s; poza tymi sekundami rozmycia nie widać
const lewe = await strona.locator("#pasy-rozmyc .ucho.lewe").boundingBox();
const pas = await strona.locator("#pasy-rozmyc .pas").boundingBox();
await strona.mouse.move(lewe.x + lewe.width / 2, lewe.y + lewe.height / 2);
await strona.mouse.down();
await strona.mouse.move(pas.x + (pas.width * 5) / 20, lewe.y + lewe.height / 2, { steps: 5 });
await strona.mouse.up();
rz = await v(() => rozmycia.map((r) => ({ ...r })));
sprawdz(rz.length === 1 && Math.abs(rz[0].od - 5) < 0.3 && Math.abs(rz[0].koniec - 20) < 0.1, `przeciągnięcie brzegu paska nie zmienia sekund rozmycia: ${JSON.stringify(rz)}`);
await v(() => {
  $("wideo").currentTime = 2;
  odswiezGlowice();
});
await strona.waitForTimeout(150);
sprawdz(await v(() => document.querySelector(".rozmycie").classList.contains("poza-czasem")), "rozmycie widać poza jego sekundami");
await v(() => {
  $("wideo").currentTime = 8;
  odswiezGlowice();
});
await strona.waitForTimeout(150);
sprawdz(await v(() => !document.querySelector(".rozmycie").classList.contains("poza-czasem")), "rozmycia nie widać w jego sekundach");
await v(() => ($("dymek").hidden = true));
await zrzut("13-rozmycie");
// Esc kończy rysowanie, kliknięcie obok chowa ramkę (rozmycie zostaje)
await strona.keyboard.press("Escape");
sprawdz((await v(() => !rozmywanie)) && (await strona.isVisible("#odtwarzacz")), "Esc nie kończy rysowania (albo zamyka edytor)");
await v(() => wybierzRozmycie(0));
await strona.mouse.click(obraz.x + obraz.w * 0.9, obraz.y + obraz.h * 0.9);
sprawdz(await v(() => wybraneRozmycie === -1 && rozmycia.length === 1), "kliknięcie obok nie chowa ramki rozmycia");
// Zapis: rozmycie trafia do zlecenia w pikselach klipu
await v(() => {
  $("zachowaj").checked = true;
  odswiezEdytor();
});
sprawdz((await strona.textContent("#eksportuj")) === "Zapisz z rozmyciem", `przycisk zapisu przy samym rozmyciu: „${await strona.textContent("#eksportuj")}”`);
await strona.click("#eksportuj");
await strona.waitForTimeout(300);
zl = await v(() => window.__zlecenia?.at(-1));
sprawdz(zl?.rozmycia?.length === 1 && Number.isInteger(zl.rozmycia[0].x) && Number.isInteger(zl.rozmycia[0].szer) && Math.abs(zl.rozmycia[0].od - 5) < 0.3, `zlecenie bez rozmycia: ${JSON.stringify(zl)}`);
// Po zapisie (brosky 1.5.8): w miejscu obrazu mniejszy kadr w kropkowanej ramce, nad nim nazwa, pod nim przyciski
await strona.waitForTimeout(150);
const poZapisie = await v(() => {
  const r = (s) => {
    const b = document.querySelector(s).getBoundingClientRect();
    return { x: b.x, y: b.y, w: b.width, h: b.height };
  };
  return {
    widac: !$("wynik").hidden && $("scena").contains($("wynik")),
    scena: r("#scena"), kadr: r("#wynik-kadr"), gora: r(".po-zapisie-gora"), akcje: r(".po-zapisie .wynik-akcje"), uchwyt: r("#wynik-ikona"),
    ramka: getComputedStyle(document.querySelector(".po-zapisie-karta")).borderTopStyle,
    pauza: $("wideo").paused,
    znak: $("wynik-znak").textContent.trim(),
    przyciski: [...document.querySelectorAll(".po-zapisie .wynik-akcje .przycisk")].filter((b) => !b.hidden).map((b) => b.textContent.trim()),
  };
});
sprawdz(poZapisie.widac && poZapisie.pauza && poZapisie.znak === "Zapisano", `po zapisie nie widać karty w miejscu obrazu: ${JSON.stringify(poZapisie)}`);
sprawdz(poZapisie.ramka === "dashed", `karta po zapisie bez kropkowanej ramki: ${poZapisie.ramka}`);
sprawdz(poZapisie.kadr.w > 100 && poZapisie.kadr.w <= poZapisie.scena.w * 0.63 && poZapisie.kadr.y + poZapisie.kadr.h <= poZapisie.scena.y + poZapisie.scena.h,
  `kadr po zapisie nie mieści się w scenie: ${JSON.stringify(poZapisie)}`);
sprawdz(poZapisie.gora.y + poZapisie.gora.h <= poZapisie.kadr.y && poZapisie.akcje.y >= poZapisie.kadr.y + poZapisie.kadr.h && poZapisie.uchwyt.x + poZapisie.uchwyt.w <= poZapisie.kadr.x,
  `układ po zapisie (nazwa nad, przyciski pod, uchwyt z lewej): ${JSON.stringify(poZapisie)}`);
const zOtworz = await v(() => /\.mp4$/i.test(wynikKlip.sciezka));
sprawdz(poZapisie.przyciski.join("|") === (zOtworz ? "Otwórz|" : "") + "Kopiuj|Pokaż w folderze", `przyciski po zapisie: ${poZapisie.przyciski}`);
await v(() => ($("dymek").hidden = true));
await zrzut("14-po-zapisie");
await kliknij("#wynik-wroc");
sprawdz(await strona.isHidden("#wynik"), "„Wróć do edycji” nie chowa karty po zapisie");
await v(() => pokazWynik(wynikKlip));
await strona.keyboard.press(" ");
sprawdz(await strona.isHidden("#wynik"), "spacja (odtwarzanie) nie chowa karty po zapisie");
await v(() => $("wideo").pause());
// Prawy przycisk na rozmyciu: menu z samym „Usuń”
const zapasRozmycia = await v(() => ({ ...rozmycia[0] }));
await v(() => {
  $("wideo").currentTime = 8;
  odswiezGlowice();
  ulozRozmycia();
});
await strona.waitForTimeout(100);
await strona.locator(".rozmycie-ramka").click({ button: "right" });
const menuRozm = await v(() => !$("menu").hidden && [...$("menu").querySelectorAll("button")].map((b) => b.textContent.trim()));
sprawdz(JSON.stringify(menuRozm) === '["Usuń"]', `prawy przycisk na rozmyciu: ${JSON.stringify(menuRozm)}`);
await kliknij("#menu button");
sprawdz(await v(() => rozmycia.length === 0 && $("menu").hidden), "„Usuń” z menu nie usuwa rozmycia");
// To samo na pasku sekund pod osią
await strona.evaluate((r) => {
  rozmycia.push(r);
  ulozRozmycia();
  odswiezEdytor();
}, zapasRozmycia);
await strona.locator("#pasy-rozmyc .pas-zakres").click({ button: "right" });
sprawdz(await v(() => !$("menu").hidden && wybraneRozmycie === 0), "prawy przycisk na pasku rozmycia nie otwiera menu");
await strona.keyboard.press("Escape");
sprawdz(await v(() => $("menu").hidden && rozmycia.length === 1), "Esc nie zamyka menu rozmycia");
await v(() => {
  $("wynik").hidden = true;
  odswiezEdytor();
});
// Ściszenie i rozmycie wracają po ponownym otwarciu klipu, bez dymku „Przywrócono…”
await v(() => {
  wyciszenia.push({ sciezka: 1, od: 1, koniec: 3, glosnosc: 0 });
  odswiezEdytor();
  zamknijOdtwarzacz();
});
pamiec = (await zapamietane())[klip.sciezka];
sprawdz(pamiec?.wyciszenia?.length === 1 && pamiec?.rozmycia?.length === 1, `ściszenia albo rozmycia nie są zapamiętane: ${JSON.stringify(pamiec)}`);
await strona.evaluate((k) => odtworz(k), klip);
await czekajNaKlip();
await strona.waitForTimeout(500);
sprawdz(await v(() => wyciszenia.length === 1 && wyciszenia[0].sciezka === 1 && rozmycia.length === 1 && Math.abs(rozmycia[0].od - 5) < 0.3), "ściszenie albo rozmycie nie wraca po ponownym otwarciu");
sprawdz(!(await v(() => document.body.innerText.includes("Przywrócono"))), "po otwarciu klipu ze zmianami pojawia się dymek „Przywrócono…”");
// Delete usuwa wybrane rozmycie
await v(() => wybierzRozmycie(0));
await strona.keyboard.press("Delete");
sprawdz((await v(() => rozmycia.length)) === 0 && (await strona.locator("#pasy-rozmyc .pas-rozmycia").count()) === 0, "Delete nie usuwa wybranego rozmycia");
await strona.click("#cofnij-edycje");
// Kliknięcie w dymek „Klip zapisany” otwiera ten klip w edytorze (1.5.8)
await v(() => zamknijOdtwarzacz());
await strona.evaluate((k) => {
  window.__klipy = [k];
  window.__klipZDymka = k.sciezka;
  return otworzKlipZDymka();
}, klip);
await strona.waitForTimeout(200);
sprawdz((await v(() => odtwarzany?.sciezka)) === klip.sciezka && (await strona.isVisible("#odtwarzacz")), "kliknięcie w dymek klipu nie otwiera go w edytorze");
sprawdz((await v(() => window.__klipZDymka)) === null, "klip z dymka nie został zabrany");
// Poprzedni / następny klip z listy
await v(() => zamknijOdtwarzacz());
await strona.evaluate((k) => {
  window.__klipy = [k, { ...k, sciezka: k.sciezka + "#drugi", nazwa: "drugi.webm" }];
  return wczytajKlipy();
}, klip);
await strona.waitForTimeout(200);
await otworzOdNowa(klip);
await strona.waitForTimeout(200);
const nr1 = await strona.textContent("#numer-klipu");
await strona.click(nr1.startsWith("1") ? "#nastepny-klip" : "#poprzedni-klip");
await strona.waitForTimeout(200);
const nawig = await v(() => ({ s: odtwarzany?.sciezka, nr: $("numer-klipu").textContent, dalej: $("nastepny-klip").disabled, wstecz: $("poprzedni-klip").disabled }));
sprawdz(/^[12] \/ 2$/.test(nr1) && nawig.s === klip.sciezka + "#drugi" && nawig.nr !== nr1 && (nawig.dalej || nawig.wstecz), `przejście do następnego klipu: ${nr1} → ${JSON.stringify(nawig)}`);
await v(() => zamknijOdtwarzacz());
await v(() => (window.__klipy = undefined));
await otworzOdNowa(klip);
await czekajNaKlip();
await strona.waitForTimeout(300);
// Znaczek „Niezapisane zmiany” na kafelku klipu w bibliotece
await v(() => przesun("koniec", 9.2) || przesun("start", 0));
await v(() => zamknijOdtwarzacz());
await strona.evaluate((k) => {
  window.__klipy = [k, { ...k, sciezka: k.sciezka + "#drugi", nazwa: "drugi.webm" }];
  return wczytajKlipy();
}, klip);
await strona.waitForTimeout(200);
const znaczki = await v(() => [...document.querySelectorAll("#siatka .karta.klip")].map((k) => (k.querySelector(".znaczek-zmian").hidden ? "" : k.querySelector(".znaczek-zmian").textContent)));
sprawdz(znaczki.join("|") === "Niezapisane zmiany · 9 s|", `znaczki zmian na kafelkach: ${JSON.stringify(znaczki)}`);
await zrzut("10-znaczek-zmian");
// Cofnięcie zmian i zamknięcie edytora zdejmuje znaczek
await strona.evaluate((k) => odtworz(k), klip);
await czekajNaKlip();
await strona.waitForTimeout(400);
await strona.click("#cofnij-edycje");
await v(() => zamknijOdtwarzacz());
sprawdz(await v(() => document.querySelector("#siatka .karta.klip .znaczek-zmian").hidden), "znaczek zmian zostaje po cofnięciu zmian");
await v(() => {
  window.__klipy = [];
  return wczytajKlipy();
});


// Pasek górny mieści się przy każdej szerokości w jednym rzędzie (bez nachodzenia), także z widocznym
// przyciskiem „Aktualizuj do X”
for (const aktualizacja of [true, false]) {
  await strona.evaluate((a) => pokazAktualizacje(a ? { wersja: "10.11.12" } : null), aktualizacja);
  for (const szerokosc of [1680, 1600, 1366, 1200, 1100, 1024, 1000, 980, 900, 860, 780, 700, 640, 560, 480]) {
    await strona.setViewportSize({ width: szerokosc, height: 800 });
    await strona.waitForTimeout(30);
    const wynik = await strona.evaluate(() => {
      const g = document.querySelector(".gora");
      const poza = [...g.querySelectorAll("button, .status, .tryb, .marka")].filter((el) => {
        if (el.hidden || el.offsetParent === null) return false;
        const r = el.getBoundingClientRect();
        return r.right > window.innerWidth + 1 || r.left < -1;
      });
      // Kolejne widoczne elementy paska: każdy zaczyna się za poprzednim i wszystkie w jednym rzędzie
      const els = [...g.querySelectorAll(".marka, .zakladki, .akcje > *")].filter((e) => !e.hidden && getComputedStyle(e).display !== "none" && e.getClientRects().length);
      const rs = els.map((e) => e.getBoundingClientRect());
      const nachodzi = [];
      for (let i = 1; i < rs.length; i++) if (rs[i].left < rs[i - 1].right - 1) nachodzi.push(`${els[i - 1].id || els[i - 1].className} / ${els[i].id || els[i].className}`);
      const srodki = rs.map((r) => r.top + r.height / 2);
      const rzedy = Math.max(...srodki) - Math.min(...srodki) > 12 ? 2 : 1;
      return { przelew: g.scrollWidth - g.clientWidth, poza: poza.map((el) => el.id || el.className), nachodzi, rzedy };
    });
    const opis = aktualizacja ? "z przyciskiem aktualizacji" : "bez przycisku aktualizacji";
    sprawdz(wynik.przelew <= 1, `pasek górny nie mieści się (${opis}, ${szerokosc} px): wystaje ${wynik.przelew} px`);
    sprawdz(wynik.poza.length === 0, `elementy paska poza oknem (${opis}, ${szerokosc} px): ${wynik.poza.join(", ")}`);
    sprawdz(wynik.nachodzi.length === 0, `elementy paska nachodzą na siebie (${opis}, ${szerokosc} px): ${wynik.nachodzi.join(", ")}`);
    sprawdz(wynik.rzedy === 1, `pasek górny łamie się na dwa rzędy (${opis}, ${szerokosc} px)`);
  }
}
await strona.evaluate(() => pokazAktualizacje(null));
await strona.setViewportSize({ width: 1100, height: 800 });

// Wsparcie (Ko-fi): własny przycisk na dole Ustawień, otwiera przeglądarkę przez rdzeń; żadnego skryptu ani obrazka z Ko-fi w oknie
sprawdz(!/ko-fi\.com|storage\.ko-fi/i.test(html.replace(/title="[^"]*"/g, "")), "index.html ładuje coś z Ko-fi (ma być tylko własny przycisk)");
await strona.click('.zakladka[data-zakladka="ustawienia"]');
await strona.waitForTimeout(100);
await strona.locator("#wesprzyj").scrollIntoViewIfNeeded();
sprawdz(await strona.isVisible("#wesprzyj"), "nie widać przycisku wsparcia na dole Ustawień");
await zrzut("wsparcie");
await strona.click("#wesprzyj");
await strona.waitForTimeout(50);
sprawdz((await strona.evaluate(() => window.__wsparcie)) === 1, "przycisk wsparcia nie woła otworz_wsparcie");
sprawdz(!(await strona.isVisible("#pasek-zapisu")), "kliknięcie wsparcia pokazało pasek niezapisanych zmian");

// 3. Okno po angielsku, z polityką bezpieczeństwa z tauri.conf.json (jak w Tauri): przełączenie
// w Ustawieniach i brak polskich napisów
const serwer = createServer((zad, odp) => {
  try {
    const plik = decodeURIComponent(new URL(zad.url, "http://x").pathname).replace(/^\/+/, "") || "index.html";
    const typ = { html: "text/html", js: "text/javascript", css: "text/css", json: "application/json", svg: "image/svg+xml" }[plik.split(".").pop()];
    odp.writeHead(200, { ...(typ ? { "Content-Type": typ + "; charset=utf-8" } : {}), "Content-Security-Policy": csp });
    odp.end(readFileSync(ui + plik));
  } catch {
    odp.writeHead(404);
    odp.end();
  }
});
await new Promise((r) => serwer.listen(0, "127.0.0.1", r));
const en = await przegladarka.newPage({ viewport: { width: 1200, height: 800 } });
en.on("pageerror", (e) => bledy.push(`EN: błąd skryptu: ${e.message}`));
await en.addInitScript(udawanyTauri);
await en.goto(`http://127.0.0.1:${serwer.address().port}/index.html`);
await en.waitForTimeout(500);
sprawdz((await en.getAttribute("html", "lang")) !== "en", "EN: okno jest po angielsku, choć w ustawieniach jest polski");
// Tak jak użytkownik: Ustawienia → Język → English → Zapisz
await en.evaluate(() => document.querySelector('[data-zakladka="ustawienia"]')?.click());
await en.waitForTimeout(200);
sprawdz((await en.locator("#jezyk option").evaluateAll((o) => o.map((x) => x.value).join(","))) === "pl,en", "EN: lista języków to nie Polski i English");
await en.selectOption("#jezyk", "en");
await en.click("#zapisz-ustawienia");
await en.waitForTimeout(800);
sprawdz((await en.evaluate(() => window.__zapisane?.cfg?.jezyk)) === "en", "EN: zapis ustawień nie wysłał języka angielskiego");
sprawdz((await en.getAttribute("html", "lang")) === "en", "EN: okno nie przełączyło się na angielski po zapisaniu");
// Po ponownym otwarciu okno od razu jest po angielsku
await en.reload();
await en.waitForTimeout(800);
sprawdz((await en.getAttribute("html", "lang")) === "en", "EN: po ponownym otwarciu okno wróciło do polskiego");
sprawdz((await en.textContent("#zakladka-ustawienia").catch(() => "")).includes("Settings") || (await en.locator("text=Settings").count()) > 0, "EN: zakładka Ustawienia nie jest przetłumaczona");
// Każdy widoczny tekst z polskimi literami w Klipach i Ustawieniach to brak w słowniku
const polskie = new Set();
const zbierz = async () => {
  for (const t of await en.evaluate(() => {
    const w = [];
    const it = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (it.nextNode()) {
      const n = it.currentNode;
      const el = n.parentElement;
      if (!el || el.closest("script, style, [hidden]") || !el.getClientRects().length) continue;
      if (/[ąćęłńóśźżĄĆĘŁŃÓŚŹŻ]/.test(n.nodeValue)) w.push(n.nodeValue.trim());
    }
    for (const el of document.querySelectorAll("[title], [aria-label], [data-pusty]"))
      for (const a of ["title", "aria-label", "data-pusty"]) if (/[ąćęłńóśźżĄĆĘŁŃÓŚŹŻ]/.test(el.getAttribute(a) || "")) w.push(`${a}: ${el.getAttribute(a)}`);
    return w;
  })) polskie.add(t);
};
await zbierz();
await en.evaluate(() => document.querySelector('[data-zakladka="ustawienia"], #zakladka-ustawienia')?.click());
await en.waitForTimeout(300);
await zbierz();
await en.evaluate(() => document.querySelector('[data-zakladka="filmy"]')?.click());
await en.waitForTimeout(300);
await zbierz();
if (process.env.ZRZUTY) await en.screenshot({ path: `${process.env.ZRZUTY}/en-filmy.png` });
await en.evaluate(() => document.querySelector('[data-zakladka="ustawienia"]')?.click());
await en.waitForTimeout(200);
if (process.env.ZRZUTY) await en.screenshot({ path: `${process.env.ZRZUTY}/en-ustawienia.png`, fullPage: true });
sprawdz(polskie.size === 0, `EN: nieprzetłumaczone teksty: ${[...polskie].join(" | ")}`);
// Teksty wpisywane w trakcie (komunikat po zapisie, status) też są po angielsku
await en.evaluate(() => document.querySelector('[data-zakladka="ustawienia"]')?.click());
await en.waitForTimeout(200);
await en.fill("#fps", "45").catch(() => {});
await en.evaluate(() => {
  const r = document.getElementById("bufor");
  r.value = String(Number(r.value) + 30);
  r.dispatchEvent(new Event("input", { bubbles: true }));
});
await en.click("#zapisz-ustawienia");
await en.waitForTimeout(400);
sprawdz((await en.textContent("#komunikat")).startsWith("Saved."), `EN: komunikat po zapisie nie jest po angielsku: ${await en.textContent("#komunikat")}`);
// Powrót na polski: od razu, bez przeładowania okna
const przeladowania = await en.evaluate(() => (window.__start ||= performance.timeOrigin));
await en.selectOption("#jezyk", "pl");
await en.click("#zapisz-ustawienia");
await en.waitForTimeout(500);
sprawdz((await en.getAttribute("html", "lang")) === "pl", "EN→PL: okno nie wróciło do polskiego");
sprawdz((await en.evaluate(() => performance.timeOrigin)) === przeladowania, "EN→PL: powrót na polski przeładował okno");
sprawdz((await en.textContent('[data-zakladka="ustawienia"]')).trim() === "Ustawienia", "EN→PL: zakładka nie wróciła do „Ustawienia”");
sprawdz((await en.getAttribute("#okno-zamknij", "title")) === "Zamknij", "EN→PL: podpowiedź przycisku nie wróciła do polskiego");
sprawdz(!/Saved\.|Settings|Clips\b|Recording/.test(await en.evaluate(() => document.body.innerText)), "EN→PL: w oknie zostały angielskie napisy");
// I znowu na angielski — bez przeładowania
await en.selectOption("#jezyk", "en");
await en.click("#zapisz-ustawienia");
await en.waitForTimeout(500);
sprawdz((await en.textContent('[data-zakladka="ustawienia"]')).trim() === "Settings", "PL→EN (drugi raz): zakładka nie jest po angielsku");
sprawdz((await en.evaluate(() => window.__bledyOkna || [])).length === 0, `EN: błędy okna: ${(await en.evaluate(() => window.__bledyOkna || [])).join(" | ")}`);
serwer.close();

// Start Clipeona: klipy pojawiają się od razu, choć ustawienia (wykrywanie enkoderów) przychodzą po 3 s
{
  const wolna = await przegladarka.newPage({ viewport: { width: 1200, height: 800 } });
  wolna.on("pageerror", (e) => bledy.push(`wolny start: błąd skryptu: ${e.message}`));
  await wolna.addInitScript(udawanyTauri);
  await wolna.addInitScript(() => {
    window.__wolneUstawienia = 3000;
    window.__klipy = [1, 2, 3].map((i) => ({ sciezka: `C:\\Klipy\\Clipeon_${i}.mp4`, nazwa: `Clipeon_${i}.mp4`, rozmiar: 50e6, czas_ms: Date.now() - i * 1000, pulpit: false, film: false }));
  });
  await wolna.goto(pathToFileURL(ui + "index.html").href);
  await wolna.waitForTimeout(600);
  sprawdz((await wolna.locator(".klip").count()) === 3, `wolny start: klipy czekają na ustawienia (${await wolna.locator(".klip").count()} z 3 po 0,6 s)`);
  await wolna.evaluate(() => (window.__klipy = []));
  await wolna.evaluate(() => wczytajKlipy());
  await wolna.waitForTimeout(3200);
  sprawdz((await wolna.textContent("#pusto-tekst")).includes("Alt+F10"), `wolny start: brak podpowiedzi przy pustej liście po wczytaniu ustawień: „${await wolna.textContent("#pusto-tekst")}”`);
  await wolna.close();
}

sprawdz((await strona.evaluate(() => window.__bledyOkna || [])).length === 0, `błędy okna: ${(await strona.evaluate(() => window.__bledyOkna || [])).join(" | ")}`);
await przegladarka.close();
if (bledy.length) {
  console.error("Test okna nie przeszedł:\n- " + bledy.join("\n- "));
  process.exit(1);
}
console.log("Test okna: OK");
