// Okno Clipeona: zakładki Klipy, Filmy (długie nagrania) i Ustawienia. Rozmawia z rdzeniem przez komendy Tauri.
// Animowane tło rysuje osobny plik tlo.js (window.Tlo), napis „Clipeon” z cząsteczek — napis.js (window.Napis).
const { invoke, convertFileSrc } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (id) => document.getElementById(id);

// Ikony Lucide (linie 1.5 px)
const IKONY = {
  sluchawki: '<path d="M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a9 9 0 0 1 18 0v7a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3"/>',
  zapisz: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
  pauza: '<rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/>',
  graj: '<polygon points="6 3 20 12 6 21 6 3"/>',
  pelny: '<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M16 3h3a2 2 0 0 1 2 2v3"/><path d="M8 21H5a2 2 0 0 1-2-2v-3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>',
  okno: '<path d="M3 8h3a2 2 0 0 0 2-2V3"/><path d="M21 8h-3a2 2 0 0 1-2-2V3"/><path d="M3 16h3a2 2 0 0 1 2 2v3"/><path d="M21 16h-3a2 2 0 0 0-2 2v3"/>',
  folder: '<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>',
  kopiuj: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
  olowek: '<path d="M21.17 6.81a1 1 0 0 0-3.98-3.98L3.84 16.17a2 2 0 0 0-.5.83l-1.32 4.35a.5.5 0 0 0 .62.62l4.35-1.32a2 2 0 0 0 .83-.5z"/><path d="m15 5 4 4"/>',
  kosz: '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>',
  zamknij: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
  odswiez: '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  minimalizuj: '<path d="M5 12h14"/>',
  maksymalizuj: '<rect width="16" height="16" x="4" y="4" rx="2"/>',
  przywroc: '<rect width="12" height="12" x="8" y="4" rx="2"/><path d="M16 16v2a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2"/>',
  nozyczki: '<circle cx="6" cy="6" r="3"/><path d="M8.12 8.12 12 12"/><path d="M20 4 8.12 15.88"/><circle cx="6" cy="18" r="3"/><path d="M14.8 14.8 20 20"/>',
  kompresja: '<path d="m15 15 6 6"/><path d="m15 9 6-6"/><path d="M21 16v5h-5"/><path d="M21 8V3h-5"/><path d="M3 16v5h5"/><path d="m3 21 6-6"/><path d="M3 8V3h5"/><path d="M9 9 3 3"/>',
  przeciagnij: '<circle cx="9" cy="12" r="1"/><circle cx="9" cy="5" r="1"/><circle cx="9" cy="19" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="15" cy="5" r="1"/><circle cx="15" cy="19" r="1"/>',
  ptaszek: '<path d="M20 6 9 17l-5-5"/>',
  pobierz: '<path d="M12 15V3"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/>',
  monitor: '<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>',
  strzalka: '<path d="m6 9 6 6 6-6"/>',
  gra: '<line x1="6" x2="10" y1="11" y2="11"/><line x1="8" x2="8" y1="9" y2="13"/><line x1="15" x2="15.01" y1="12" y2="12"/><line x1="18" x2="18.01" y1="10" y2="10"/><path d="M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z"/>',
  mikrofon: '<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" x2="12" y1="19" y2="22"/>',
  mikrofonWyl: '<line x1="2" x2="22" y1="2" y2="22"/><path d="M18.89 13.23A7.12 7.12 0 0 0 19 12v-2"/><path d="M5 10v2a7 7 0 0 0 12 5"/><path d="M15 9.34V5a3 3 0 0 0-5.68-1.33"/><path d="M9 9v3a3 3 0 0 0 5.12 2.12"/><line x1="12" x2="12" y1="19" y2="22"/>',
  glosnik: '<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/><path d="M19.364 18.364a9 9 0 0 0 0-12.728"/>',
  glosnikWyl: '<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><line x1="22" x2="16" y1="9" y2="15"/><line x1="16" x2="22" y1="9" y2="15"/>',
  kadr: '<path d="M6 2v14a2 2 0 0 0 2 2h14"/><path d="M18 22V8a2 2 0 0 0-2-2H2"/>',
  wstecz: '<path d="m15 18-6-6 6-6"/>',
  dalej: '<path d="m9 18 6-6-6-6"/>',
  rozmycie: '<path d="M12 22a7 7 0 0 0 7-7c0-2-1-3.9-3-5.5s-3.5-4-4-6.5c-.5 2.5-2 4.9-4 6.5C6 11.1 5 13 5 15a7 7 0 0 0 7 7z"/>',
  nagraj: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="3.5" fill="currentColor"/>',
  stop: '<rect width="12" height="12" x="6" y="6" rx="2" fill="currentColor"/>',
  gwiazdka: '<path d="M12 2.8l2.8 5.8 6.3.9-4.6 4.4 1.1 6.3L12 17.2l-5.6 3 1.1-6.3-4.6-4.4 6.3-.9z"/>',
  lupa: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  kalendarz: '<rect width="18" height="16" x="3" y="5" rx="3"/><path d="M3 10h18M8 3v4M16 3v4"/>',
  film: '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 3v18"/><path d="M3 7.5h4"/><path d="M3 12h18"/><path d="M3 16.5h4"/><path d="M17 3v18"/><path d="M17 7.5h4"/><path d="M17 16.5h4"/>',
};
const ikona = (n) => `<svg class="ikona" viewBox="0 0 24 24" aria-hidden="true">${IKONY[n]}</svg>`;
const zIkona = (n, tekst) => `${ikona(n)}<span>${tekst}</span>`;

let cfg = null; // ostatnio wczytany config
let stan = { nagrywa: false, pauza: false, bledy: [], tryb: "gra", ekran: "", monitor: "" };
let biblioteka = "klipy"; // co pokazuje lista: "klipy" albo "filmy"

// ---------- Start ----------
// Stan nagrywania i przyciski okna ustawiamy na samej górze: gdyby dalsza część skryptu
// rzuciła błąd, okno i tak pokaże, czy Clipeon nagrywa, i da się je zamknąć.

listen("stan", (e) => pokazStan(e.payload));
invoke("stan").then(pokazStan);

// ---------- Pasek tytułu ----------

const okno = window.__TAURI__.window.getCurrentWindow();
$("okno-min").innerHTML = ikona("minimalizuj");
$("okno-zamknij").innerHTML = ikona("zamknij");
$("okno-min").addEventListener("click", () => okno.minimize());
$("okno-max").addEventListener("click", () => okno.toggleMaximize());
// Zamknięcie niszczy okno (i WebView); nagrywanie działa dalej w zasobniku
$("okno-zamknij").addEventListener("click", () => okno.close());
// Krzyżyk albo Alt+F4 przy niezapisanych ustawieniach: najpierw pytanie (moznaWyjsc niżej)
okno.onCloseRequested(async (e) => {
  if (!niezapisane()) return; // okno zamknie się samo
  e.preventDefault();
  if (await moznaWyjsc()) okno.destroy();
});

async function odswiezMaksymalizacje() {
  const max = await okno.isMaximized();
  $("okno-max").innerHTML = ikona(max ? "przywroc" : "maksymalizuj");
  $("okno-max").title = max ? "Przywróć" : "Maksymalizuj";
  $("okno-max").setAttribute("aria-label", $("okno-max").title);
}
odswiezMaksymalizacje();
okno.onResized(odswiezMaksymalizacje);

// ---------- Drobne pomocnicze ----------

function dymek(tekst) {
  const d = $("dymek");
  d.textContent = tekst;
  d.hidden = false;
  clearTimeout(dymek.t);
  dymek.t = setTimeout(() => (d.hidden = true), 3000);
}

const formatMB = (b) => (b >= 1e9 ? `${(b / 1e9).toFixed(1)} GB` : `${Math.round(b / 1e6)} MB`);
// Długość klipu: „0:30”, „12:05”; od godziny „1:06:52” (filmy)
const formatCzas = (s) => {
  s = Math.round(s);
  const g = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return `${g ? `${g}:${String(m).padStart(2, "0")}` : m}:${String(s % 60).padStart(2, "0")}`;
};
const formatData = (ms) =>
  new Date(ms).toLocaleString(window.Jezyk?.locale || "pl-PL", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

// ---------- Pigułka: podświetlenie przesuwające się między przyciskami grupy ----------
// Jeden element na grupę, przesuwany transformacją (karta graficzna, bez przeliczania układu).
// Każde kliknięcie ustawia tylko cel, a przejście CSS rusza z miejsca, w którym pigułka akurat jest,
// więc szybkie klikanie nie zostawia jej w połowie drogi. Zmiana rozmiaru okna, czcionki albo
// napisu przestawia ją bez animacji (ResizeObserver).

const PIGULKI = new Map(); // kontener -> selektor wybranego przycisku

const obserwatorPigulek = new ResizeObserver((wpisy) => {
  const kontenery = new Set(wpisy.map((w) => w.target.closest("[data-pigulka]")));
  for (const k of kontenery) if (k) ulozPigulke(k, false);
});

function dodajPigulke(kontener, selektor) {
  const p = document.createElement("span");
  p.className = "pigulka";
  p.setAttribute("aria-hidden", "true");
  kontener.prepend(p);
  kontener.dataset.pigulka = "";
  PIGULKI.set(kontener, selektor);
  obserwatorPigulek.observe(kontener);
  for (const b of kontener.children) if (b !== p) obserwatorPigulek.observe(b);
}

function ulozPigulke(kontener, animuj = true) {
  const p = kontener.querySelector(":scope > .pigulka");
  const cel = kontener.querySelector(PIGULKI.get(kontener));
  if (!p) return;
  if (!cel || !cel.offsetWidth) {
    p.classList.remove("widoczna");
    return;
  }
  // Pierwsze pokazanie i zmiana rozmiaru: od razu na miejsce, bez przejazdu przez pół paska
  const skok = !animuj || !p.classList.contains("widoczna");
  if (skok) p.classList.add("bez-animacji");
  p.style.width = `${cel.offsetWidth}px`;
  p.style.height = `${cel.offsetHeight}px`;
  p.style.transform = `translate(${cel.offsetLeft}px, ${cel.offsetTop}px)`;
  p.classList.add("widoczna");
  if (skok) {
    p.getBoundingClientRect(); // zatwierdza pozycję, zanim wrócą przejścia
    p.classList.remove("bez-animacji");
  }
}

// ---------- Zakładki ----------

dodajPigulke(document.querySelector(".zakladki"), '.zakladka[aria-selected="true"]');

// Klipy i Filmy to ta sama lista (widok-klipy), tylko z innymi plikami
async function pokazZakladke(nazwa) {
  if (nazwa !== "ustawienia" && nazwa !== "filmy") nazwa = "klipy";
  // Ustawienia już widać: nie wczytujemy ich od nowa, bo zniknęłyby niezapisane zmiany
  // (testerowi „sam zmieniał się mikrofon” — formularz wracał do zapisanych wartości)
  if (nazwa === "ustawienia" && !$("widok-ustawienia").hidden) return;
  if (!(await moznaWyjsc())) return;
  for (const b of document.querySelectorAll(".zakladka")) {
    b.setAttribute("aria-selected", String(b.dataset.zakladka === nazwa));
  }
  ulozPigulke(document.querySelector(".zakladki"));
  const lista = nazwa !== "ustawienia";
  $("widok-klipy").hidden = !lista;
  $("widok-ustawienia").hidden = lista;
  if (lista) {
    biblioteka = nazwa;
    wczytajKlipy();
  } else wczytajUstawienia();
}

for (const b of document.querySelectorAll(".zakladka")) {
  b.addEventListener("click", () => pokazZakladke(b.dataset.zakladka));
}

// ---------- Stan nagrywania ----------

function pokazStan(s) {
  stan = s;
  const kropka = $("kropka");
  // Żółta kropka: strażnik wznawia nagrywanie albo dźwięk przełącza się na nowe urządzenie
  const klasa = s.bledy.length ? "blad" : s.wznawianie || s.przelaczanie ? "wznawianie" : s.nagrywa ? "nagrywa" : "";
  kropka.className = "kropka " + klasa;
  $("status").className = "status " + klasa;
  const pulpit = s.tryb === "pulpit";
  const tekst = s.bledy.length
    ? "Nie nagrywa"
    : s.wznawianie
      ? "Wznawiam…"
      : s.przelaczanie
        ? "Przełączam…"
        : s.pauza
          ? "Wstrzymane"
          : s.czeka_na_gre
            ? `Czekam na ${s.wybrana_gra}`
            : pulpit
              ? "Nagrywa pulpit"
              : s.gra
                ? `Nagrywa: ${s.gra}`
                : "Nagrywa";
  // Pasek z wyjaśnieniem i przyciskami, gdy coś nie działa
  // Czarny obraz to ostrzeżenie (żółte): nagrywanie działa, ale Windows może oddawać puste klatki
  const problem = s.bledy[0] || (s.wznawianie && `Wznawiam nagrywanie: ${s.wznawianie}`) || s.uwaga_obrazu;
  $("baner").hidden = !problem;
  if (problem) {
    $("baner-tytul").textContent = s.bledy.length
      ? "Clipeon ma problem"
      : s.wznawianie
        ? "Clipeon wznawia nagrywanie"
        : "Nagranie jest czarne";
    $("baner-opis").textContent = problem;
    $("baner-kropka").className = "kropka " + (s.bledy.length ? "blad" : "wznawianie");
  }
  // Przy nagrywaniu widać klatki zapisanego trybu — od razu wiadomo, czy pulpit idzie w 30, czy w 60
  const fps = cfg && (pulpit ? cfg.fps_pulpitu : cfg.fps);
  $("status-tekst").textContent = s.nagrywa && !s.pauza && !s.bledy.length && !s.wznawianie && !s.przelaczanie && fps ? `${tekst} · ${fps} kl./s` : tekst;
  // Przekreślony mikrofon, gdy Clipeon nagrywa bez mikrofonu; żółty, gdy mikrofon nagrywa, ale chyba nie głos
  // (cisza cyfrowa, zamarzł, zapasowe urządzenie, blokada w prywatności Windows) — wyjaśnienie w podpowiedzi
  const uwagaMik = s.mikrofon !== false && s.uwaga_mikrofonu;
  $("status-mik").innerHTML = ikona(uwagaMik ? "mikrofon" : "mikrofonWyl");
  $("status-mik").hidden = s.mikrofon !== false && !uwagaMik;
  $("status-mik").classList.toggle("uwaga", !!uwagaMik);
  $("status-mik").title = uwagaMik || "Mikrofon wyłączony";
  $("status").title = s.bledy.length
    ? s.bledy.join("\n")
    : s.przelaczanie && !s.wznawianie
      ? `Nowe urządzenie dźwięku: ${s.przelaczanie}.`
      : "";
  $("pauza").innerHTML = s.pauza ? zIkona("graj", "Wznów") : zIkona("pauza", "Wstrzymaj");
  $("zapisz-klip").disabled = !s.nagrywa;
  $("status").classList.toggle("czeka", !!s.czeka_na_gre);
  pokazFilm(s);
  pokazDroge(s);
  pokazTryb(s);
}

// ---------- Film (długie nagrywanie) ----------

let filmOd = null; // kiedy zaczął się trwający film (zegar okna), null = film nie trwa
let zegarFilmu = 0;

function pokazFilm(s) {
  const trwa = s.film != null;
  filmOd = trwa ? Date.now() - s.film * 1000 : null;
  const b = $("film");
  b.classList.toggle("trwa", trwa);
  b.setAttribute("aria-pressed", String(trwa));
  b.disabled = !!s.film_zapis || (!trwa && !s.nagrywa);
  const skrot = cfg && cfg.skrot_filmu ? ` (${cfg.skrot_filmu})` : "";
  b.title = s.film_zapis
    ? "Składam nagranie w jeden plik"
    : trwa
      ? `Zakończ film i zapisz go${skrot}`
      : `Nagraj film${skrot}.`;
  b.setAttribute("aria-label", s.film_zapis ? "Zapisuję film" : trwa ? "Zakończ film" : "Nagraj film");
  odswiezPrzyciskFilmu();
  // Zegar tyka tylko, gdy film trwa
  if (trwa && !zegarFilmu) zegarFilmu = setInterval(odswiezPrzyciskFilmu, 1000);
  if (!trwa && zegarFilmu) {
    clearInterval(zegarFilmu);
    zegarFilmu = 0;
  }
  // Zajęty skrót filmu: uwaga w ustawieniach (film da się wtedy włączyć przyciskiem)
  $("skrot-filmu-uwaga").hidden = !s.skrot_filmu_blad;
  $("skrot-filmu-uwaga").textContent = s.skrot_filmu_blad || "";
  $("skrot-znacznika-uwaga").hidden = !s.skrot_znacznika_blad;
  $("skrot-znacznika-uwaga").textContent = s.skrot_znacznika_blad || "";
  // Zapisany film jest zmniejszany w tle do formatu z ustawień
  $("film-zmniejszanie").hidden = s.film_zmniejszanie == null;
  $("film-zmniejszanie").textContent = `Zmniejszam film: ${s.film_zmniejszanie ?? 0}%`;
}

const formatDlugi = (s) => {
  s = Math.max(0, Math.floor(s));
  const g = Math.floor(s / 3600);
  const reszta = `${String(Math.floor((s % 3600) / 60)).padStart(g ? 2 : 1, "0")}:${String(s % 60).padStart(2, "0")}`;
  return g ? `${g}:${reszta}` : reszta;
};

function odswiezPrzyciskFilmu() {
  $("film").innerHTML = stan.film_zapis
    ? zIkona("film", "Zapisuję film…")
    : filmOd != null
      ? zIkona("stop", formatDlugi((Date.now() - filmOd) / 1000))
      : zIkona("nagraj", "Nagraj film");
}

$("film").addEventListener("click", () => invoke("przelacz_film"));
listen("film-zapisany", () => {
  dymek("Film zapisany");
  odswiezKlipyGdyWidac();
});
listen("film-zmniejszony", () => {
  dymek("Film zmniejszony");
  if (!$("widok-klipy").hidden) wczytajKlipy();
});
listen("film-blad", (e) => dymek(String(e.payload)));

// Którym sposobem Clipeon naprawdę przechwytuje obraz (przy „Automatycznie” wybiera sam)
const DROGI = { dda: "Desktop Duplication", "dda-ram": "Desktop Duplication przez RAM", gfx: "Windows Graphics Capture", potok: "Tryb zgodności" };

function pokazDroge(s) {
  const nazwa = DROGI[s.droga];
  $("metoda-teraz").textContent = !nazwa
    ? ""
    : s.ramka
      ? `Teraz: ${nazwa} (z ramką).`
      : `Teraz: ${nazwa}.`;
}

// ---------- Tryb (Gra | Pulpit), wybór ekranu i gry ----------

let zmianaTrybu = false; // przełącznik czeka na nowy stan z rdzenia
let ostatniWybor = null;

const przyciskiTrybu = () => $("tryb").querySelectorAll("[data-tryb]");
dodajPigulke($("tryb"), ".segment.wybrany");

function zaznaczTryb(tryb) {
  for (const b of przyciskiTrybu()) {
    const wybrany = b.dataset.tryb === tryb;
    b.classList.toggle("wybrany", wybrany);
    b.setAttribute("aria-checked", String(wybrany));
  }
  ulozPigulke($("tryb"));
}

function pokazTryb(s) {
  zmianaTrybu = false;
  zaznaczTryb(s.tryb);
  for (const b of przyciskiTrybu()) b.disabled = false;
  // Obok przełącznika: w trybie pulpitu wybór ekranu, w trybie gry wybór gry
  const pulpit = s.tryb === "pulpit";
  const opis = pulpit ? s.ekran || "Ekran" : s.wybrana_gra || "Automatycznie";
  $("wybor").innerHTML = `${ikona(pulpit ? "monitor" : "gra")}<span class="etykieta-wyboru"></span><svg class="ikona strzalka" viewBox="0 0 24 24" aria-hidden="true">${IKONY.strzalka}</svg>`;
  $("wybor").querySelector(".etykieta-wyboru").textContent = opis; // nazwa gry pochodzi z okna programu
  $("wybor").title = pulpit ? `Nagrywany ekran: ${opis} (zmień)` : `Nagrywana gra: ${opis} (zmień)`;
  $("wybor").setAttribute("aria-label", $("wybor").title);
  $("lista-wyboru").setAttribute("aria-label", pulpit ? "Który ekran nagrywać" : "Którą grę nagrywać");
  // Tryb lub ekran zmienione z paska / zasobnika — formularz ustawień nie może ich potem cofnąć
  const wybor = `${s.tryb}|${s.monitor}`;
  if (cfg && wybor !== ostatniWybor) {
    ostatniWybor = wybor;
    cfg.tryb = s.tryb;
    const pole = pulpit ? "monitor_pulpitu" : "monitor";
    cfg[pole] = s.monitor;
    const select = $(pulpit ? "monitor-pulpitu" : "monitor");
    if ([...select.options].some((o) => o.value === s.monitor)) {
      select.value = s.monitor;
      if (zapisane) zapisane[pole] = s.monitor; // to nie jest zmiana do zapisania
    }
  }
  // Karta jakości trybu, który teraz nagrywa
  for (const k of document.querySelectorAll("[data-tryb-karty]")) k.classList.toggle("aktywna", k.dataset.trybKarty === s.tryb);
  if (cfg) odswiezFormularz();
}

async function ustawTryb(zmiana) {
  if (zmianaTrybu) return;
  zmianaTrybu = true;
  // Pigułka jedzie od razu; gdyby rdzeń odmówił, nowy stan przesunie ją z powrotem
  if (zmiana.tryb) zaznaczTryb(zmiana.tryb);
  for (const b of przyciskiTrybu()) b.disabled = true;
  try {
    await invoke("ustaw_tryb", { tryb: zmiana.tryb ?? null, monitor: zmiana.monitor ?? null });
  } catch (e) {
    dymek(String(e));
  } finally {
    // Nowy stan zwykle przychodzi zdarzeniem; gdyby nic się nie zmieniło, odblokowujemy sami
    pokazStan(await invoke("stan"));
  }
}

for (const b of przyciskiTrybu()) {
  b.addEventListener("click", () => {
    if (b.dataset.tryb === stan.tryb) return;
    ustawTryb({ tryb: b.dataset.tryb });
    const pulpit = b.dataset.tryb === "pulpit";
    const jakosc = cfg ? ` · ${pulpit ? cfg.fps_pulpitu : cfg.fps} kl./s, ${pulpit ? cfg.bitrate_pulpitu_mbps : cfg.bitrate_mbps} Mb/s` : "";
    dymek(`${pulpit ? "Nagrywam pulpit" : "Nagrywam grę"}${jakosc}`);
  });
}

function zamknijListeWyboru() {
  $("lista-wyboru").hidden = true;
  $("wybor").setAttribute("aria-expanded", "false");
}

// Pozycje listy na pasku: ekrany (tryb pulpitu) albo działające gry (tryb gry)
async function pozycjeWyboru() {
  if (stan.tryb === "pulpit") {
    const monitory = await invoke("monitory");
    const biezacy = stan.monitor || monitory.find((m) => m.glowny)?.id;
    return monitory.map((m) => ({
      tytul: `Ekran ${m.numer}${m.glowny ? " · główny" : ""}`,
      opis: `${m.nazwa} — ${m.szerokosc}×${m.wysokosc}${m.hz ? `, ${m.hz} Hz` : ""}${m.hdr ? ", HDR" : ""}`,
      wybrany: m.id === biezacy,
      wybierz: () => ustawTryb({ monitor: m.id }),
    }));
  }
  const gra = (proces, nazwa, tytul, opis) => ({
    tytul,
    opis,
    wybrany: proces.toLowerCase() === (stan.gra_proces || "").toLowerCase(),
    wybierz: async () => {
      await invoke("ustaw_gre", { proces, nazwa });
      pokazStan(await invoke("stan"));
    },
  });
  const gry = await invoke("gry");
  return [
    gra("", "", "Automatycznie", "Nagrywa cały czas, nazwę bierze z okna na wierzchu"),
    ...gry.map((g) => gra(g.proces, g.nazwa, g.nazwa, `Nagrywa tylko, gdy działa ${g.proces}`)),
  ];
}

$("wybor").addEventListener("click", async (e) => {
  e.stopPropagation();
  const lista = $("lista-wyboru");
  if (!lista.hidden) return zamknijListeWyboru();
  const pozycje = await pozycjeWyboru();
  lista.replaceChildren(
    ...pozycje.map((p) => {
      const b = document.createElement("button");
      b.type = "button";
      b.setAttribute("role", "option");
      b.setAttribute("aria-selected", String(p.wybrany));
      const tytul = document.createElement("span");
      tytul.textContent = p.tytul;
      const opis = document.createElement("span");
      opis.className = "pomoc";
      opis.textContent = p.opis;
      b.append(tytul, opis);
      b.addEventListener("click", () => {
        zamknijListeWyboru();
        if (!p.wybrany) p.wybierz();
      });
      return b;
    })
  );
  if (!pozycje.length) lista.textContent = "Nie znaleziono monitorów";
  lista.hidden = false;
  $("wybor").setAttribute("aria-expanded", "true");
  lista.querySelector('[aria-selected="true"]')?.focus();
});

document.addEventListener("click", (e) => {
  if (!e.target.closest(".wybor")) zamknijListeWyboru();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !$("lista-wyboru").hidden) {
    zamknijListeWyboru();
    $("wybor").focus();
  }
});

// ---------- Diagnostyka do zgłoszenia błędu ----------

async function kopiujDiagnostyke() {
  try {
    const tekst = await invoke("diagnostyka");
    await navigator.clipboard.writeText(tekst);
    dymek("Diagnostyka skopiowana");
  } catch (e) {
    dymek(`Nie udało się skopiować: ${e}`);
  }
}
$("baner-diagnostyka").addEventListener("click", kopiujDiagnostyke);
$("kopiuj-diagnostyke").addEventListener("click", kopiujDiagnostyke);
$("pokaz-dziennik").addEventListener("click", () => invoke("otworz_log"));

$("pauza").addEventListener("click", () => invoke("przelacz_pauze"));
$("baner-ponow").addEventListener("click", () => {
  invoke("uruchom_ponownie");
  dymek("Uruchamiam nagrywanie od nowa…");
});
$("baner-log").addEventListener("click", () => invoke("otworz_log"));
$("zapisz-klip").addEventListener("click", () => {
  invoke("zapisz_klip");
  dymek("Zapisuję klip…");
});

// ---------- Klipy ----------

let kolejkaMiniatur = [];
let aktywneMiniatury = 0;

// Miniatury generuje ffmpeg — najwyżej dwie naraz, żeby nie obciążać komputera
function pobierzMiniature(klip, karta) {
  kolejkaMiniatur.push({ klip, karta });
  pompujMiniatury();
}

function pompujMiniatury() {
  while (aktywneMiniatury < 2 && kolejkaMiniatur.length) {
    const { klip, karta } = kolejkaMiniatur.shift();
    aktywneMiniatury++;
    invoke("miniatura", { sciezka: klip.sciezka })
      .then((m) => {
        const img = karta.querySelector("img");
        img.onload = () => img.classList.add("gotowa");
        img.src = m.obraz;
        if (m.dlugosc > 0) {
          klip.dlugosc = m.dlugosc;
          const d = karta.querySelector(".dlugosc");
          d.textContent = formatCzas(m.dlugosc);
          d.hidden = false;
        }
        // Gra zapisana w metadanych klipu (lista zna ją tylko, gdy miniatura już była)
        if (m.gra && m.gra !== klip.gra) {
          klip.gra = m.gra;
          poznanoGre(karta, klip);
        }
      })
      .catch(() => {})
      .finally(() => {
        aktywneMiniatury--;
        pompujMiniatury();
      });
  }
}

// Ustawienia przy pierwszym wczytaniu listy: tylko do napisu przy pustej liście (skrót, długość bufora).
// Komenda "ustawienia" czeka na wykrycie enkoderów (1–3 s po starcie Clipeona), więc lista na nią
// nie czeka — dawniej klipy pojawiały się dopiero po tych paru sekundach (zgłoszenie brosky’ego 2026-12-04).
let cfgDlaListy = null;
function wczytajCfgDlaListy() {
  if (cfg) return;
  cfgDlaListy ||= invoke("ustawienia")
    .then((u) => {
      if (!cfg) cfg = u.cfg;
      opiszPustaListe();
    })
    .catch(() => {})
    .finally(() => (cfgDlaListy = null));
}

function opiszPustaListe() {
  if (!cfg) return;
  const filmy = biblioteka === "filmy";
  $("pusto-tekst").textContent = !filmy
    ? `Naciśnij ${cfg.skrot} w grze, aby zapisać ostatnie ${cfg.bufor_sekundy} s.`
    : cfg.skrot_filmu
      ? `${cfg.skrot_filmu} albo „Nagraj film”.`
      : "Kliknij „Nagraj film”.";
}

async function wczytajKlipy() {
  wczytajCfgDlaListy();
  const wszystkie = await invoke("klipy");
  // Zakładka Filmy pokazuje długie nagrania, Klipy — całą resztę
  const filmy = biblioteka === "filmy";
  const klipy = wszystkie.filter((k) => !!k.film === filmy);
  $("biblioteka-tytul").textContent = filmy ? "Filmy" : "Klipy";
  $("pusto-tytul").textContent = filmy ? "Brak filmów" : "Brak klipów";
  kolejkaMiniatur = [];
  zatrzymajPodglad();
  zamknijListeGier();
  zamknijMenuDaty();
  $("szukaj").value = filtr().tekst;
  // Zaznaczenie przeżywa odświeżenie listy (bez klipów, których już nie ma)
  kolejnosc = klipy;
  const istniejace = new Set(klipy.map((k) => k.sciezka));
  for (const s of [...zaznaczone]) if (!istniejace.has(s)) zaznaczone.delete(s);
  const kontener = $("siatka");
  kontener.replaceChildren();
  let siatka = null;
  let sekcja = null;
  $("pusto").hidden = klipy.length > 0;
  $("narzedzia").hidden = klipy.length === 0;
  if (cfg) opiszPustaListe();
  else $("pusto-tekst").textContent = "";

  for (const klip of klipy) {
    // Nowa sekcja daty (klipy są posortowane od najnowszego)
    const nazwaSekcji = sekcjaDaty(klip.czas_ms);
    if (nazwaSekcji !== sekcja) {
      sekcja = nazwaSekcji;
      const naglowek = document.createElement("h2");
      naglowek.className = "sekcja";
      const nazwa = document.createElement("span");
      nazwa.textContent = sekcja;
      const licznik = document.createElement("span");
      licznik.className = "licznik";
      naglowek.append(nazwa, licznik);
      siatka = document.createElement("div");
      siatka.className = "siatka";
      kontener.append(naglowek, siatka);
    }
    const karta = document.createElement("button");
    karta.className = "karta klip";
    // 1.6.1: kadr, pod nim gra z ikoną, data i rozmiar; gwiazdka w prawym górnym rogu, długość w dolnym
    karta.innerHTML = `
      <div class="obraz"><img alt=""><span class="graj">${ikona("graj")}</span>
        <span class="zaznacz" role="checkbox" aria-checked="false" aria-label="Zaznacz" tabindex="-1">${ikona("ptaszek")}</span>
        <span class="gwiazdka" role="button" aria-pressed="false" tabindex="-1">${ikona("gwiazdka")}</span>
        <span class="rog"><span class="znaczek-zmian" hidden></span><span class="dlugosc" hidden></span></span></div>
      <div class="opis"><h3><span class="ikona-gry" hidden></span><span class="nazwa-klipu"></span></h3><p class="pomoc"></p></div>`;
    karta.title = klip.nazwa;
    opiszKafelek(karta, klip);
    odswiezGwiazdke(karta, klip);
    karta.dataset.sciezka = klip.sciezka;
    karta.addEventListener("click", (e) => {
      if (poPrzeciaganiu) return;
      if (e.target.closest(".gwiazdka")) return przelaczUlubiony(klip);
      // Ctrl: przełącz, Shift: zakres od ostatnio klikniętego, a gdy coś jest zaznaczone — zwykły klik też zaznacza
      if (e.ctrlKey || e.metaKey) przelaczZaznaczenie(klip);
      else if (e.shiftKey && kotwica) zaznaczZakres(kotwica, klip);
      else if (zaznaczone.size || e.target.closest(".zaznacz")) przelaczZaznaczenie(klip);
      else return odtworz(klip);
      kotwica = e.shiftKey ? kotwica : klip;
    });
    przeciagalny(karta, () => klip.sciezka);
    karta.addEventListener("pointerenter", () => zaplanujPodglad(karta, klip));
    karta.addEventListener("pointerleave", zatrzymajPodglad);
    karta.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      pokazMenu(e.clientX, e.clientY, klip);
    });
    siatka.append(karta);
    pobierzMiniature(klip, karta);
  }
  odswiezFiltry();
  odswiezZnaczkiZmian();
  odswiezZaznaczenie();
  // Edytor otwarty przed wczytaniem listy (np. z dymka): poprzedni / następny klip według nowej listy
  if (odtwarzany) odswiezNawigacje();
}

// ---------- Kafelki klipów: nazwa gry, ikona i filtry gier ----------

/** Grupa klipu w filtrach nad listą: gra z metadanych, „Pulpit” albo „Inne” (klip bez nazwy gry). */
const grupaKlipu = (klip) => (klip.pulpit ? "Pulpit" : klip.gra || "Inne");

/** Napis na kafelku: gra albo program z metadanych („Pulpit · Google Chrome” w trybie pulpitu). */
const nazwaGryKlipu = (klip) => (klip.pulpit ? (klip.gra ? `Pulpit · ${klip.gra}` : "Pulpit") : klip.gra);

function opiszKafelek(karta, klip) {
  const nazwa = nazwaGryKlipu(klip);
  // Własna nazwa z „Zmień nazwę” idzie na górę, gra pod nią. Klip bez nazwy gry (sprzed 1.5.6 albo
  // z samego pulpitu) — w tytule zostaje data, jak dawniej
  karta.querySelector(".nazwa-klipu").textContent = klip.wlasna || nazwa || formatData(klip.czas_ms);
  karta.querySelector(".pomoc").textContent = klip.wlasna
    ? [nazwa, formatData(klip.czas_ms), formatMB(klip.rozmiar)].filter(Boolean).join(" · ")
    : nazwa
      ? `${formatData(klip.czas_ms)} · ${formatMB(klip.rozmiar)}`
      : formatMB(klip.rozmiar);
  karta.dataset.grupa = grupaKlipu(klip);
  const znak = karta.querySelector(".ikona-gry");
  znak.hidden = !klip.gra;
  if (klip.gra) ikonaGry(klip.gra, znak);
}

// Ikony gier z pliku .exe (Clipeon zapisuje je przy nagrywaniu); jedna prośba na nazwę
const ikonyGier = new Map();

function ikonaGry(nazwa, znak) {
  // Zanim przyjdzie ikona (albo gdy jej nie ma): pierwsza litera na kolorze wyliczonym z nazwy
  let h = 0;
  for (const z of nazwa) h = (h * 31 + z.codePointAt(0)) % 360;
  znak.style.setProperty("--odcien", h);
  znak.dataset.litera = [...nazwa.trim()][0]?.toUpperCase() || "?";
  if (!ikonyGier.has(nazwa)) ikonyGier.set(nazwa, invoke("ikona_programu", { nazwa }).catch(() => null));
  ikonyGier.get(nazwa).then((url) => {
    if (!url) return znak.classList.remove("z-obrazkiem");
    let img = znak.querySelector("img");
    if (!img) {
      img = document.createElement("img");
      img.alt = "";
      znak.append(img);
    }
    img.src = url;
    znak.classList.add("z-obrazkiem");
  });
}

// ---------- Szukanie w bibliotece: gra, data i ulubione (osobno w Klipach i w Filmach) ----------
// Wszystkie filtry działają naraz. Gry: przy kilku — pigułki z każdą grą; przy wielu (np. 100) — pięć
// ostatnio granych i „+ N gier”, a cała lista rozwija się pod polem szukania i zawęża przy pisaniu.
// Wybrana gra staje się plakietką w polu.

const nowyFiltr = () => ({ gra: "", tekst: "", data: "zawsze", dzien: "", ulubione: false });
const filtry = { klipy: nowyFiltr(), filmy: nowyFiltr() };
const filtr = () => filtry[biblioteka];
/** Do tylu grup pigułki pokazują wszystko; przy większej liczbie — 5 ostatnio granych i „+ N gier”. */
const MAKS_PIGULEK = 6;
const DZIEN_MS = 86400000;

const poczatekDnia = (ms) => {
  const d = new Date(ms);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
};
const kluczDnia = (ms) => {
  const d = new Date(ms);
  return `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`;
};
const zawiera = (tekst, fraza) => tekst.toLocaleLowerCase().includes(fraza.toLocaleLowerCase());

/** Czy klip mieści się w wybranym czasie (dzisiaj, ostatnie 7 / 30 dni, jeden dzień z kalendarza). */
function pasujeData(klip, f) {
  if (f.data === "dzien") return kluczDnia(klip.czas_ms) === f.dzien;
  const dni = { dzisiaj: 1, 7: 7, 30: 30 }[f.data];
  return !dni || klip.czas_ms >= poczatekDnia(Date.now()) - (dni - 1) * DZIEN_MS;
}

/** Czy klip przechodzi przez filtry (bez daty, gdy `bezDaty` — kalendarz pokazuje dni z takimi klipami). */
function pasuje(klip, f = filtr(), bezDaty = false) {
  if (f.gra && grupaKlipu(klip) !== f.gra) return false;
  // Wpisany tekst bez wybranej gry: klipy, których gra (albo program przy pulpicie) go zawiera
  const fraza = f.tekst.trim();
  if (!f.gra && fraza && !zawiera(`${grupaKlipu(klip)} ${klip.gra} ${klip.wlasna || ""}`, fraza)) return false;
  if (f.ulubione && !klip.ulubiony) return false;
  return bezDaty || pasujeData(klip, f);
}

/** Grupy klipów zakładki (gry, Pulpit, Inne): liczba klipów i czas ostatniego. */
function grupyKlipow() {
  const grupy = new Map();
  for (const k of kolejnosc) {
    const nazwa = grupaKlipu(k);
    const g = grupy.get(nazwa) || { nazwa, ile: 0, ostatni: 0, gra: k.pulpit ? "" : k.gra };
    g.ile++;
    g.ostatni = Math.max(g.ostatni, k.czas_ms);
    grupy.set(nazwa, g);
  }
  return [...grupy.values()];
}
// Pulpit i Inne na końcu listy, gry przed nimi
const naKoncu = (nazwa) => (nazwa === "Pulpit" ? 1 : nazwa === "Inne" ? 2 : 0);

function odmianaGier(n) {
  if (n === 1) return "1 gra";
  const r = n % 10, s = n % 100;
  return r >= 2 && r <= 4 && (s < 12 || s > 14) ? `${n} gry` : `${n} gier`;
}

/** Pigułki gier pod polem szukania i ukrycie klipów, które nie pasują. */
function odswiezFiltry() {
  const f = filtr();
  const grupy = grupyKlipow();
  if (f.gra && !grupy.some((g) => g.nazwa === f.gra)) f.gra = "";
  const duzo = grupy.length > MAKS_PIGULEK;
  const widoczne = duzo
    ? [...grupy].sort((a, b) => b.ostatni - a.ostatni).slice(0, MAKS_PIGULEK - 1)
    : [...grupy].sort((a, b) => naKoncu(a.nazwa) - naKoncu(b.nazwa) || b.ile - a.ile || a.nazwa.localeCompare(b.nazwa));
  const pigulka = (grupa, napis, ile) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "filtr";
    b.dataset.grupa = grupa;
    const nazwa = document.createElement("span");
    nazwa.textContent = napis;
    const licznik = document.createElement("span");
    licznik.className = "licznik";
    licznik.textContent = ile;
    b.append(nazwa, licznik);
    return b;
  };
  const pasek = $("filtry");
  // Pigułki mają sens dopiero, gdy jest z czego wybierać
  pasek.hidden = grupy.length < 2;
  pasek.replaceChildren(pigulka("", "Wszystkie", kolejnosc.length), ...widoczne.map((g) => pigulka(g.nazwa, g.nazwa, g.ile)));
  if (duzo) {
    const wiecej = document.createElement("button");
    wiecej.type = "button";
    wiecej.className = "filtr wiecej";
    wiecej.textContent = `+ ${odmianaGier(grupy.length - widoczne.length)}`;
    pasek.append(wiecej);
  }
  pokazPasujace();
}

/** Ukrywa kafelki, które nie pasują (i puste sekcje dat); liczniki, podsumowanie i przyciski od nowa. */
function pokazPasujace() {
  const f = filtr();
  const pasujace = kolejnosc.filter((k) => pasuje(k, f));
  const widoczne = new Set(pasujace.map((k) => k.sciezka));
  for (const k of document.querySelectorAll("#siatka .karta.klip")) k.hidden = !widoczne.has(k.dataset.sciezka);
  for (const siatka of document.querySelectorAll("#siatka .siatka")) {
    const ile = siatka.querySelectorAll(".karta.klip:not([hidden])").length;
    const naglowek = siatka.previousElementSibling;
    siatka.hidden = naglowek.hidden = ile === 0;
    naglowek.querySelector(".licznik").textContent = ile;
  }
  for (const b of $("filtry").querySelectorAll(".filtr[data-grupa]")) b.setAttribute("aria-pressed", String(b.dataset.grupa === f.gra));
  // Podsumowanie obok tytułu liczy to, co widać
  $("podsumowanie").textContent = pasujace.length
    ? `${pasujace.length} ${odmiana(pasujace.length)} · ${formatMB(pasujace.reduce((a, k) => a + k.rozmiar, 0))}`
    : "";
  $("nic-nie-pasuje").hidden = !kolejnosc.length || pasujace.length > 0;
  odswiezPasekSzukania();
  // Zaznaczenie i Shift+klik działają tylko na widocznych klipach
  for (const s of [...zaznaczone]) if (!widoczne.has(s)) zaznaczone.delete(s);
  odswiezZaznaczenie();
  if (odtwarzany) odswiezNawigacje();
}

/** Plakietka wybranej gry w polu, napis na przycisku daty i stan „Ulubione”. */
function odswiezPasekSzukania() {
  const f = filtr();
  $("plakietka-gry").hidden = !f.gra;
  $("plakietka-nazwa").textContent = f.gra;
  const znak = $("plakietka-ikona");
  const gra = f.gra && grupyKlipow().find((g) => g.nazwa === f.gra)?.gra;
  znak.hidden = !gra;
  if (gra) ikonaGry(gra, znak);
  $("szukaj").placeholder = f.gra ? "" : "Szukaj gry…";
  $("szukaj-ramka").classList.toggle("z-plakietka", !!f.gra);
  $("przycisk-daty").innerHTML = zIkona("kalendarz", napisDaty(f));
  $("przycisk-daty").classList.toggle("wlaczony", f.data !== "zawsze");
  $("filtr-ulubione").setAttribute("aria-pressed", String(f.ulubione));
}

const SZYBKIE_DATY = [["zawsze", "Kiedykolwiek"], ["dzisiaj", "Dzisiaj"], ["7", "Ostatnie 7 dni"], ["30", "Ostatnie 30 dni"]];

function napisDaty(f) {
  if (f.data !== "dzien") return SZYBKIE_DATY.find(([d]) => d === f.data)[1];
  const [r, m, d] = f.dzien.split("-").map(Number);
  const data = new Date(r, m - 1, d);
  const opcje = { day: "numeric", month: "short", ...(r !== new Date().getFullYear() && { year: "numeric" }) };
  return data.toLocaleDateString(window.Jezyk?.locale || "pl-PL", opcje);
}

function wyczyscFiltry() {
  filtry[biblioteka] = nowyFiltr();
  $("szukaj").value = "";
  zamknijListeGier();
  zamknijMenuDaty();
  pokazPasujace();
}

$("filtry").addEventListener("click", (e) => {
  const b = e.target.closest(".filtr");
  if (!b) return;
  if (b.classList.contains("wiecej")) {
    $("szukaj").focus();
    return pokazListeGier();
  }
  wybierzGre(b.dataset.grupa);
});
$("wyczysc-filtry").addEventListener("click", wyczyscFiltry);
$("filtr-ulubione").innerHTML = zIkona("gwiazdka", "Ulubione");
$("filtr-ulubione").addEventListener("click", () => {
  filtr().ulubione = !filtr().ulubione;
  pokazPasujace();
});

// --- Pole szukania i lista gier ---

$("lupa").innerHTML = ikona("lupa");
$("plakietka-usun").innerHTML = ikona("zamknij");
let aktywnaGra = -1;

function wybierzGre(nazwa) {
  const f = filtr();
  f.gra = nazwa;
  f.tekst = "";
  $("szukaj").value = "";
  zamknijListeGier();
  pokazPasujace();
}

/** Lista gier pod polem: wszystkie albo te, które zawierają wpisany tekst, od ostatnio granej. */
function pokazListeGier() {
  const fraza = $("szukaj").value.trim();
  const grupy = grupyKlipow()
    .filter((g) => !fraza || zawiera(g.nazwa, fraza))
    .sort((a, b) => naKoncu(a.nazwa) - naKoncu(b.nazwa) || b.ostatni - a.ostatni);
  const lista = $("lista-gier");
  lista.replaceChildren(
    ...grupy.map((g, i) => {
      const b = document.createElement("button");
      b.type = "button";
      b.id = `gra-z-listy-${i}`;
      b.setAttribute("role", "option");
      b.dataset.grupa = g.nazwa;
      const znak = document.createElement("span");
      znak.className = "ikona-gry";
      znak.hidden = !g.gra;
      if (g.gra) ikonaGry(g.gra, znak);
      const nazwa = document.createElement("span");
      nazwa.className = "nazwa";
      nazwa.textContent = g.nazwa;
      const licznik = document.createElement("span");
      licznik.className = "licznik";
      licznik.textContent = g.ile;
      b.append(znak, nazwa, licznik);
      return b;
    }),
  );
  if (!grupy.length) {
    const brak = document.createElement("p");
    brak.className = "pomoc";
    brak.textContent = "Nie ma takiej gry";
    lista.append(brak);
  }
  aktywnaGra = fraza && grupy.length ? 0 : -1;
  lista.hidden = false;
  $("szukaj").setAttribute("aria-expanded", "true");
  podswietlGre();
}

function podswietlGre() {
  const opcje = [...$("lista-gier").querySelectorAll("[role=option]")];
  opcje.forEach((b, i) => b.setAttribute("aria-selected", String(i === aktywnaGra)));
  const aktywna = opcje[aktywnaGra];
  if (aktywna) {
    $("szukaj").setAttribute("aria-activedescendant", aktywna.id);
    aktywna.scrollIntoView({ block: "nearest" });
  } else $("szukaj").removeAttribute("aria-activedescendant");
}

function zamknijListeGier() {
  $("lista-gier").hidden = true;
  $("szukaj").setAttribute("aria-expanded", "false");
  $("szukaj").removeAttribute("aria-activedescendant");
  aktywnaGra = -1;
}

$("szukaj").addEventListener("focus", () => {
  zamknijMenuDaty();
  pokazListeGier();
});
// Kliknięcie w pole, gdy lista była zamknięta Escapem
$("szukaj").addEventListener("click", () => $("lista-gier").hidden && pokazListeGier());
$("szukaj").addEventListener("input", () => {
  filtr().tekst = $("szukaj").value;
  pokazListeGier();
  pokazPasujace();
});
$("szukaj").addEventListener("keydown", (e) => {
  const ile = $("lista-gier").querySelectorAll("[role=option]").length;
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    if ($("lista-gier").hidden) return pokazListeGier();
    if (!ile) return;
    aktywnaGra = (aktywnaGra + (e.key === "ArrowDown" ? 1 : -1) + ile) % ile;
    podswietlGre();
  } else if (e.key === "Enter") {
    e.preventDefault();
    const b = $("lista-gier").querySelectorAll("[role=option]")[aktywnaGra];
    if (b && !$("lista-gier").hidden) wybierzGre(b.dataset.grupa);
  } else if (e.key === "Escape") {
    // Najpierw zamyka listę, potem czyści tekst, na końcu wychodzi z pola
    e.stopPropagation();
    if (!$("lista-gier").hidden) zamknijListeGier();
    else if ($("szukaj").value) {
      $("szukaj").value = filtr().tekst = "";
      pokazPasujace();
    } else $("szukaj").blur();
  } else if (e.key === "Backspace" && !$("szukaj").value && filtr().gra) {
    wybierzGre("");
    pokazListeGier();
  }
});
// Wybór z listy myszką: mousedown nie zabiera fokusu polu, więc lista nie znika przed kliknięciem
$("lista-gier").addEventListener("mousedown", (e) => e.preventDefault());
$("lista-gier").addEventListener("click", (e) => {
  const b = e.target.closest("[role=option]");
  if (b) wybierzGre(b.dataset.grupa);
});
$("plakietka-usun").addEventListener("click", () => {
  wybierzGre("");
  $("szukaj").focus();
});

// --- Data: szybkie zakresy i kalendarz z kropkami w dniach z klipami ---

let miesiacKalendarza = new Date();
const DNI_TYGODNIA = ["Pn", "Wt", "Śr", "Cz", "Pt", "So", "Nd"];

function otworzMenuDaty() {
  zamknijListeGier();
  const f = filtr();
  const [r, m] = f.data === "dzien" ? f.dzien.split("-").map(Number) : [new Date().getFullYear(), new Date().getMonth() + 1];
  miesiacKalendarza = new Date(r, m - 1, 1);
  rysujMenuDaty();
  $("menu-daty").hidden = false;
  $("przycisk-daty").setAttribute("aria-expanded", "true");
  $("menu-daty").querySelector('[aria-pressed="true"]')?.focus();
}

function zamknijMenuDaty() {
  $("menu-daty").hidden = true;
  $("przycisk-daty").setAttribute("aria-expanded", "false");
}

function rysujMenuDaty() {
  const f = filtr();
  const klipy = kolejnosc.filter((k) => pasuje(k, f, true));
  $("daty-szybkie").replaceChildren(
    ...SZYBKIE_DATY.map(([data, napis]) => {
      const b = document.createElement("button");
      b.type = "button";
      b.dataset.data = data;
      b.setAttribute("aria-pressed", String(f.data === data));
      const tekst = document.createElement("span");
      tekst.textContent = napis;
      const licznik = document.createElement("span");
      licznik.className = "licznik";
      licznik.textContent = klipy.filter((k) => pasujeData(k, { data })).length;
      b.append(tekst, licznik);
      return b;
    }),
  );
  // Kalendarz: miesiąc od poniedziałku; dni z klipami mają kropkę, dni bez klipów są wyszarzone
  const ileDnia = new Map();
  for (const k of klipy) ileDnia.set(kluczDnia(k.czas_ms), (ileDnia.get(kluczDnia(k.czas_ms)) || 0) + 1);
  const r = miesiacKalendarza.getFullYear(), m = miesiacKalendarza.getMonth();
  $("miesiac-nazwa").textContent = `${MIESIACE[m]} ${r}`;
  const teraz = new Date();
  $("miesiac-dalej").disabled = r > teraz.getFullYear() || (r === teraz.getFullYear() && m >= teraz.getMonth());
  const pola = DNI_TYGODNIA.map((d) => {
    const s = document.createElement("span");
    s.className = "dzien-tygodnia";
    s.textContent = d;
    return s;
  });
  const przesuniecie = (new Date(r, m, 1).getDay() + 6) % 7;
  for (let i = 0; i < przesuniecie; i++) pola.push(document.createElement("span"));
  const dzis = kluczDnia(Date.now());
  for (let d = 1; d <= new Date(r, m + 1, 0).getDate(); d++) {
    const klucz = `${r}-${m + 1}-${d}`;
    const ile = ileDnia.get(klucz) || 0;
    const b = document.createElement("button");
    b.type = "button";
    b.className = "dzien";
    b.dataset.dzien = klucz;
    b.textContent = d;
    b.disabled = !ile;
    b.classList.toggle("ma-klipy", ile > 0);
    b.classList.toggle("dzis", klucz === dzis);
    b.setAttribute("aria-pressed", String(f.data === "dzien" && f.dzien === klucz));
    if (ile) b.title = `${ile} ${odmiana(ile)}`;
    pola.push(b);
  }
  $("kalendarz-dni").replaceChildren(...pola);
}

$("przycisk-daty").addEventListener("click", () => ($("menu-daty").hidden ? otworzMenuDaty() : zamknijMenuDaty()));
$("daty-szybkie").addEventListener("click", (e) => {
  const b = e.target.closest("[data-data]");
  if (!b) return;
  filtr().data = b.dataset.data;
  zamknijMenuDaty();
  pokazPasujace();
});
$("kalendarz-dni").addEventListener("click", (e) => {
  const b = e.target.closest(".dzien");
  if (!b || b.disabled) return;
  Object.assign(filtr(), { data: "dzien", dzien: b.dataset.dzien });
  zamknijMenuDaty();
  pokazPasujace();
});
$("miesiac-wstecz").innerHTML = ikona("wstecz");
$("miesiac-dalej").innerHTML = ikona("dalej");
for (const [id, krok] of [["miesiac-wstecz", -1], ["miesiac-dalej", 1]]) {
  $(id).addEventListener("click", () => {
    miesiacKalendarza = new Date(miesiacKalendarza.getFullYear(), miesiacKalendarza.getMonth() + krok, 1);
    rysujMenuDaty();
  });
}

// Kliknięcie obok zamyka listę gier i kalendarz; Escape w kalendarzu też
document.addEventListener("click", (e) => {
  if (!e.target.closest(".szukaj, #lista-gier, .filtr.wiecej")) zamknijListeGier();
  if (!e.target.closest("#menu-daty, #przycisk-daty")) zamknijMenuDaty();
});
$("menu-daty").addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  e.stopPropagation();
  zamknijMenuDaty();
  $("przycisk-daty").focus();
});
// Ctrl+F: szukanie w bibliotece
document.addEventListener("keydown", (e) => {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.key.toLowerCase() !== "f") return;
  if ($("widok-klipy").hidden || !$("odtwarzacz").hidden || $("narzedzia").hidden) return;
  e.preventDefault();
  $("szukaj").focus();
  $("szukaj").select();
});

// --- Ulubione: gwiazdka na kafelku, w edytorze i w menu pod prawym przyciskiem ---

function odswiezGwiazdke(karta, klip) {
  const g = karta.querySelector(".gwiazdka");
  const opis = klip.ulubiony ? "Usuń z ulubionych" : "Dodaj do ulubionych";
  g.setAttribute("aria-pressed", String(!!klip.ulubiony));
  g.title = opis;
  g.setAttribute("aria-label", opis);
  karta.classList.toggle("ulubiony", !!klip.ulubiony);
}

async function przelaczUlubiony(klip) {
  const ulubiony = !klip.ulubiony;
  try {
    await invoke("ustaw_ulubiony", { sciezka: klip.sciezka, ulubiony });
  } catch (e) {
    return dymek(`Nie udało się zapisać gwiazdki: ${e}`);
  }
  // Ten sam klip bywa dwoma obiektami (lista i edytor otwarty przed odświeżeniem listy)
  for (const k of [klip, odtwarzany, ...kolejnosc]) if (k?.sciezka === klip.sciezka) k.ulubiony = ulubiony;
  const karta = [...document.querySelectorAll("#siatka .karta.klip")].find((k) => k.dataset.sciezka === klip.sciezka);
  if (karta) odswiezGwiazdke(karta, klip);
  if (odtwarzany?.sciezka === klip.sciezka) odswiezGwiazdkeEdytora();
  pokazPasujace();
}

// „Zmień nazwę”: pole wpisywania nad napisem kafelka (Enter = zapisz, Esc = zostaw)
function zmienNazwe(klip) {
  const karta = [...document.querySelectorAll("#siatka .karta.klip")].find((k) => k.dataset.sciezka === klip.sciezka);
  if (!karta) return;
  document.querySelector(".pole-nazwy")?.remove();
  const napis = karta.querySelector(".nazwa-klipu");
  const r = karta.querySelector(".opis h3").getBoundingClientRect();
  const pole = document.createElement("input");
  pole.className = "pole-nazwy";
  pole.type = "text";
  pole.maxLength = 80;
  pole.spellcheck = false;
  pole.value = klip.wlasna || "";
  pole.placeholder = napis.textContent;
  Object.assign(pole.style, { left: `${r.left - 6}px`, top: `${r.top + r.height / 2}px`, width: `${Math.max(r.width + 12, 160)}px` });
  document.body.append(pole);
  pole.focus();
  pole.select();
  let koniec = false;
  const zakoncz = async (zapisz) => {
    if (koniec) return;
    koniec = true;
    const nazwa = pole.value.trim();
    pole.remove();
    if (!zapisz || !nazwa || nazwa === klip.wlasna) return;
    let nowa;
    try {
      nowa = await invoke("zmien_nazwe_klipu", { sciezka: klip.sciezka, nazwa });
    } catch (e) {
      return dymek(String(e));
    }
    // Zapamiętane zmiany z edytora idą za klipem
    const pamiec = czytajPamiecEdycji();
    if (klip.sciezka in pamiec) {
      pamiec[nowa] = pamiec[klip.sciezka];
      delete pamiec[klip.sciezka];
      piszPamiecEdycji(pamiec);
    }
    await wczytajKlipy();
  };
  pole.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") zakoncz(true);
    else if (e.key === "Escape") zakoncz(false);
  });
  pole.addEventListener("blur", () => zakoncz(true));
}

function odswiezGwiazdkeEdytora() {
  const b = $("odtw-ulubiony");
  const tak = !!odtwarzany?.ulubiony;
  const opis = tak ? "Usuń z ulubionych" : "Dodaj do ulubionych";
  b.setAttribute("aria-pressed", String(tak));
  b.title = opis;
  b.setAttribute("aria-label", opis);
}
$("odtw-ulubiony").innerHTML = ikona("gwiazdka");
$("odtw-ulubiony").addEventListener("click", () => odtwarzany && przelaczUlubiony(odtwarzany));

// --- Podgląd po najechaniu: klip gra bez dźwięku na kafelku, kreska na dole pokazuje postęp ---
// Najwyżej jeden naraz i dopiero po chwili trzymania myszki (przejazd po liście niczego nie uruchamia).

let podglad = null;
const PODGLAD_PO_MS = 450;

function zaplanujPodglad(karta, klip) {
  zatrzymajPodglad();
  if (zaznaczone.size || poPrzeciaganiu) return;
  const czasomierz = setTimeout(() => {
    const v = document.createElement("video");
    v.className = "podglad";
    v.muted = true;
    v.loop = true;
    v.playsInline = true;
    v.preload = "auto";
    const kreska = document.createElement("span");
    kreska.className = "postep-podgladu";
    v.addEventListener("timeupdate", () => {
      if (v.duration > 0) kreska.style.transform = `scaleX(${v.currentTime / v.duration})`;
    });
    v.addEventListener("playing", () => karta.classList.add("podglad-gra"), { once: true });
    v.src = convertFileSrc(klip.sciezka);
    karta.querySelector(".obraz").append(v, kreska);
    v.play().catch(() => {});
    podglad.wideo = v;
    podglad.kreska = kreska;
  }, PODGLAD_PO_MS);
  podglad = { karta, czasomierz, wideo: null, kreska: null };
}

function zatrzymajPodglad() {
  if (!podglad) return;
  clearTimeout(podglad.czasomierz);
  podglad.karta.classList.remove("podglad-gra");
  if (podglad.wideo) {
    podglad.wideo.pause();
    podglad.wideo.removeAttribute("src");
    podglad.wideo.load(); // zwalnia plik i dekoder od razu
    podglad.wideo.remove();
    podglad.kreska.remove();
  }
  podglad = null;
}

/** Nazwa gry poznana dopiero z miniatury (nowy klip): napis na kafelku i liczniki filtrów od nowa. */
let filtryZaChwile = 0;
function poznanoGre(karta, klip) {
  opiszKafelek(karta, klip);
  clearTimeout(filtryZaChwile);
  filtryZaChwile = setTimeout(odswiezFiltry, 150);
}

// ---------- Zaznaczanie wielu klipów ----------

const zaznaczone = new Set();
let kolejnosc = [];
let kotwica = null;

function przelaczZaznaczenie(klip) {
  if (zaznaczone.has(klip.sciezka)) zaznaczone.delete(klip.sciezka);
  else zaznaczone.add(klip.sciezka);
  odswiezZaznaczenie();
}

function zaznaczZakres(od, doKlipu) {
  const a = kolejnosc.findIndex((k) => k.sciezka === od.sciezka);
  const b = kolejnosc.findIndex((k) => k.sciezka === doKlipu.sciezka);
  if (a < 0 || b < 0) return przelaczZaznaczenie(doKlipu);
  for (const k of kolejnosc.slice(Math.min(a, b), Math.max(a, b) + 1)) {
    if (pasuje(k)) zaznaczone.add(k.sciezka);
  }
  odswiezZaznaczenie();
}

function wyczyscZaznaczenie() {
  zaznaczone.clear();
  kotwica = null;
  odswiezZaznaczenie();
}

function odmianaZaznaczonych(n) {
  const co = biblioteka === "filmy" ? "film" : "klip";
  if (n === 1) return `1 ${co} zaznaczony`;
  const r = n % 10, s = n % 100;
  return r >= 2 && r <= 4 && (s < 12 || s > 14) ? `${n} ${co}y zaznaczone` : `${n} ${co}ów zaznaczonych`;
}

function odswiezZaznaczenie() {
  for (const karta of document.querySelectorAll(".klip")) {
    const tak = zaznaczone.has(karta.dataset.sciezka);
    karta.classList.toggle("zaznaczony", tak);
    karta.querySelector(".zaznacz").setAttribute("aria-checked", String(tak));
  }
  const n = zaznaczone.size;
  $("siatka").classList.toggle("tryb-zaznaczania", n > 0);
  $("pasek-zaznaczenia").hidden = n === 0;
  $("ile-zaznaczonych").textContent = odmianaZaznaczonych(n);
  $("usun-zaznaczone").innerHTML = zIkona("kosz", "Usuń zaznaczone");
}

$("zaznacz-wszystko").addEventListener("click", () => {
  for (const k of kolejnosc) if (pasuje(k)) zaznaczone.add(k.sciezka);
  odswiezZaznaczenie();
});
$("odznacz").addEventListener("click", wyczyscZaznaczenie);
$("usun-zaznaczone").addEventListener("click", async () => {
  const lista = [...zaznaczone];
  if (!lista.length) return;
  // Okno Tauri: confirm() zwraca obietnicę — bez await klip szedł do Kosza bez pytania
  if (!(await confirm(`Przenieść do Kosza: ${odmianaZaznaczonych(lista.length).replace(/ zaznacz\S+$/, "")}?`))) return;
  let bledy = 0;
  for (const sciezka of lista) {
    try {
      await invoke("usun_klip", { sciezka });
      zaznaczone.delete(sciezka);
      zapomnijEdycje(sciezka);
    } catch {
      bledy++;
    }
  }
  dymek(bledy ? `Nie udało się usunąć ${bledy} z ${lista.length} (są w użyciu)` : "Przeniesiono do Kosza");
  wczytajKlipy();
});

// Nazwa sekcji dla daty klipu: Dzisiaj, Wczoraj, 2–6 dni temu, W tym miesiącu, potem miesiąc i rok
const MIESIACE = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];

function sekcjaDaty(ms) {
  const d = new Date(ms);
  const dzis = new Date();
  const poczatekDnia = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const dni = Math.round((poczatekDnia(dzis) - poczatekDnia(d)) / 86400000);
  if (dni <= 0) return "Dzisiaj";
  if (dni === 1) return "Wczoraj";
  if (dni <= 6) return `${dni} dni temu`;
  if (d.getFullYear() === dzis.getFullYear() && d.getMonth() === dzis.getMonth()) return "Wcześniej w tym miesiącu";
  return d.getFullYear() === dzis.getFullYear() ? MIESIACE[d.getMonth()] : `${MIESIACE[d.getMonth()]} ${d.getFullYear()}`;
}

function odmiana(n) {
  const co = biblioteka === "filmy" ? "film" : "klip";
  if (n === 1) return co;
  const r = n % 10, s = n % 100;
  return r >= 2 && r <= 4 && (s < 12 || s > 14) ? `${co}y` : `${co}ów`;
}

$("odswiez").addEventListener("click", wczytajKlipy);
$("otworz-folder").addEventListener("click", () => invoke("otworz_folder"));

// ---------- Przeciąganie pliku do innych aplikacji ----------

// Po przesunięciu myszy o kilka pikseli z wciśniętym przyciskiem system przejmuje przeciąganie
// prawdziwego pliku (Discord, Eksplorator, przeglądarka). Zwykły klik działa jak dotąd.
// `zrodlo` zwraca ścieżkę pliku (albo obietnicę — np. gdy trzeba najpierw zapisać przyciętą wersję).
let poPrzeciaganiu = false;
let myszWcisnieta = false;
let przeciaganyEl = null;
addEventListener("pointerdown", () => (myszWcisnieta = true), true);
addEventListener("pointerup", () => (myszWcisnieta = false), true);

function koniecPrzeciagania() {
  myszWcisnieta = false;
  if (przeciaganyEl) przeciaganyEl.classList.remove("ciagniety");
  przeciaganyEl = null;
}
listen("przeciaganie-koniec", koniecPrzeciagania);

function przeciagalny(el, zrodlo) {
  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    const [x0, y0] = [e.clientX, e.clientY];
    const ruch = async (m) => {
      if (Math.hypot(m.clientX - x0, m.clientY - y0) < 6) return;
      koniec();
      poPrzeciaganiu = true;
      setTimeout(() => (poPrzeciaganiu = false), 400);
      // Podgląd maleje i blednie — pod kursorem jest już miniatura pliku
      el.classList.add("ciagniety");
      przeciaganyEl = el;
      try {
        const sciezka = await zrodlo();
        if (!sciezka) return koniecPrzeciagania();
        if (!myszWcisnieta) {
          // Przygotowanie pliku trwało dłużej niż trzymanie myszy
          koniecPrzeciagania();
          return dymek("Plik gotowy — przeciągnij jeszcze raz");
        }
        await invoke("przeciagnij", { sciezka });
      } catch (err) {
        koniecPrzeciagania();
        dymek(String(err));
      }
    };
    const koniec = () => {
      removeEventListener("pointermove", ruch);
      removeEventListener("pointerup", koniec);
    };
    addEventListener("pointermove", ruch);
    addEventListener("pointerup", koniec);
  });
  // Bez obrazka przeciągania z przeglądarki
  el.addEventListener("dragstart", (e) => e.preventDefault());
}

// ---------- Edytor: odtwarzacz, przycinanie, kompresja ----------

let odtwarzany = null;
let zakres = { start: 0, koniec: 0 };
let dlugosc = 0;
let rozmiarDocelowy = null; // null = bez zmian, inaczej MB
let eksportTrwa = false;
let formatZapisu = "mp4"; // "mp4", "gif" albo "webp"
const INFO_DOMYSLNE = { sciezki_audio: 1, fps: 0, szerokosc: 0, wysokosc: 0, webp: false, znaczniki: [] };
let infoKlipu = INFO_DOMYSLNE;
// GIF i WebP: najdłuższy fragment (tak samo pilnuje tego rdzeń)
const ANIMACJA_MAX = 15;
const animacja = () => formatZapisu !== "mp4";
// Kadr w pikselach klipu { x, y, szer, wys } (null = cały obraz); kadrowanie = ramka do przesuwania na obrazie
let kadr = null;
let kadrowanie = false;
let proporcjeKadru = 0; // 0 = dowolne, inaczej szerokość / wysokość
// Podgląd głośności na żywo: osobne ścieżki dźwięku przez Web Audio
const dzwiek = { ctx: null, sciezki: [], klip: null };

const ROZMIARY = [null, 10, 20, 50, 100];
// Zapamiętane zmiany każdego klipu (patrz „zapamiętane zmiany każdego klipu”)
const PAMIEC_EDYCJI = "clipeon.edycje";
const EDYCJE_MAX = 300; // najstarsze ponad tę liczbę są zapominane
let edytowany = null; // ścieżka klipu, którego zmiany zapamiętujemy (null = nic)
let doPrzywrocenia = {};
let zapamietaneZakres = null; // { start, koniec } z pamięci — używa go wczytanie długości klipu
let zapisEdycji = null;
// Ściszone fragmenty ścieżek: { sciezka (numer w sciezkiGlosu, null = wszystkie), od, koniec (s klipu), glosnosc (0..1) }
let wyciszenia = [];
// Rozmyte prostokąty: { x, y, szer, wys } w pikselach klipu i { od, koniec } w sekundach; rozmywanie = rysowanie nowych
let rozmycia = [];
let rozmywanie = false;
let wybraneRozmycie = -1;


function odtworz(klip) {
  if (eksportTrwa && odtwarzany) return dymek("Poczekaj, aż skończy się zapisywanie");
  zapamietajEdycje(); // zmiany poprzednio otwartego klipu
  zamknijOkienkoWyciszenia();
  kreskaWyciszenia = null;
  odtwarzany = klip;
  // Tytuł edytora jak napis na kafelku: gra (albo „Pulpit · program”), a bez niej data
  const nazwaGry = klip.wlasna || (klip.pulpit ? (klip.gra ? `Pulpit · ${klip.gra}` : "") : klip.gra || "");
  $("odtw-tytul").textContent = nazwaGry ? `${nazwaGry} · ${formatData(klip.czas_ms)}` : formatData(klip.czas_ms);
  $("odtw-opis").textContent = `${klip.nazwa} · ${formatMB(klip.rozmiar)}`;
  odswiezGwiazdkeEdytora();
  $("wynik").hidden = true;
  $("postep").hidden = true;
  $("eksport-info").textContent = "";
  $("zachowaj").checked = false;
  rozmiarDocelowy = null;
  formatZapisu = "mp4";
  kadr = null;
  kadrowanie = false;
  wyciszenia = [];
  rozmycia = [];
  rozmywanie = false;
  wybraneRozmycie = -1;
  dlugosc = 0;
  infoKlipu = INFO_DOMYSLNE;
  ulozZnaczniki();
  ostatniEksport = null;
  wyczyscHistorie();
  wczytajEdycje(klip);
  zatrzymajDzwiekNaZywo();
  przygotujGlosnosc(klip);
  const v = $("wideo");
  // Znacznik w adresie omija pamięć podręczną WebView — po „Zastąp oryginał” plik ma tę samą nazwę,
  // ale inną treść, a stary, zapamiętany rozmiar zostawiał pusty podgląd
  v.src = `${convertFileSrc(klip.sciezka)}?v=${Date.now()}`;
  ustawPredkosc(1);
  odswiezNawigacje();
  ulozRozmycia();
  przywrocEdycje();
  $("odtwarzacz").hidden = false;
  window.Tlo?.odswiez(); // tło stoi, gdy zasłania je edytor
  window.Napis?.odswiez();
  v.play().catch(() => {});
  $("odtw-zamknij").focus();
}

function zamknijOdtwarzacz() {
  if (eksportTrwa) return dymek("Poczekaj, aż skończy się zapisywanie");
  if (wPelnym()) document.exitFullscreen().catch(() => {});
  zapamietajEdycje();
  edytowany = null;
  zamknijOkienkoWyciszenia();
  odswiezZnaczkiZmian();
  const v = $("wideo");
  v.pause();
  v.removeAttribute("src");
  v.load(); // zwalnia plik, żeby dało się go usunąć
  zatrzymajDzwiekNaZywo();
  $("odtwarzacz").hidden = true;
  window.Tlo?.odswiez();
  window.Napis?.odswiez();
  odtwarzany = null;
}

// Komunikat tylko przy prawdziwym braku obsługi kodeka (nie przy celowym zwolnieniu pliku w trakcie zapisu)
const BRAK_PODGLADU = "Brak podglądu HEVC (rozszerzenie HEVC z Microsoft Store).";
$("wideo").addEventListener("error", () => {
  const v = $("wideo");
  if (!odtwarzany || !v.getAttribute("src") || eksportTrwa || !v.error || v.error.code !== 4) return;
  $("eksport-info").textContent = BRAK_PODGLADU;
});
$("wideo").addEventListener("loadeddata", () => {
  const info = $("eksport-info").textContent;
  if (info === BRAK_PODGLADU || info === window.Jezyk?.t(BRAK_PODGLADU)) $("eksport-info").textContent = "";
});

$("wideo").addEventListener("loadedmetadata", () => {
  dlugosc = $("wideo").duration || 0;
  zakres = zakresStartowy();
  if (zakres.start > 0) $("wideo").currentTime = zakres.start;
  przywrocEdycje();
  odswiezEdytor();
  ulozKadr();
  ulozRozmycia();
  ulozZnaczniki();
  ulozSkale();
});

// Odtwarzanie tylko w zaznaczonym zakresie (w pętli)
$("wideo").addEventListener("timeupdate", () => {
  const v = $("wideo");
  if (v.currentTime >= zakres.koniec - 0.02 && !v.paused) v.currentTime = zakres.start;
  odswiezGlowice();
});
$("wideo").addEventListener("play", odswiezPrzyciskGraj);
$("wideo").addEventListener("pause", odswiezPrzyciskGraj);
$("wideo").addEventListener("click", () => !poPrzeciaganiu && przelaczGraj());

// ---------- Pełny ekran w podglądzie ----------

const wPelnym = () => !!document.fullscreenElement;

function przelaczPelnyEkran() {
  const okno = $("okno-odtwarzacza");
  if (wPelnym()) document.exitFullscreen().catch(() => {});
  // Pełny ekran bierze całą nakładkę, więc oś czasu i przyciski zostają widoczne
  else okno.requestFullscreen().catch(() => dymek("Pełny ekran jest niedostępny"));
}

function odswiezPelnyEkran() {
  const pelny = wPelnym();
  $("pelny-ekran").innerHTML = ikona(pelny ? "okno" : "pelny");
  $("pelny-ekran").title = pelny ? "Wyjdź z pełnego ekranu (F)" : "Pełny ekran (F)";
  $("pelny-ekran").setAttribute("aria-label", $("pelny-ekran").title);
  $("okno-odtwarzacza").classList.toggle("pelny", pelny);
  if (pelny) obudzSterowanie();
}

document.addEventListener("fullscreenchange", odswiezPelnyEkran);
odswiezPelnyEkran();
$("pelny-ekran").addEventListener("click", przelaczPelnyEkran);
$("wideo").addEventListener("dblclick", przelaczPelnyEkran);

// W pełnym ekranie sterowanie chowa się po 2 s bez ruchu myszy
let ukryjSterowanie = null;

function obudzSterowanie() {
  const okno = $("okno-odtwarzacza");
  okno.classList.remove("bez-sterowania");
  clearTimeout(ukryjSterowanie);
  if (!wPelnym()) return;
  ukryjSterowanie = setTimeout(() => {
    if (wPelnym() && !$("wideo").paused) okno.classList.add("bez-sterowania");
  }, 2000);
}

$("okno-odtwarzacza").addEventListener("mousemove", obudzSterowanie);
$("okno-odtwarzacza").addEventListener("mouseleave", () => clearTimeout(ukryjSterowanie));

function przelaczGraj() {
  const v = $("wideo");
  if (!$("wynik").hidden) ukryjWynik();
  if (v.paused) {
    if (v.currentTime < zakres.start || v.currentTime >= zakres.koniec - 0.05) v.currentTime = zakres.start;
    v.play().catch(() => {});
  } else v.pause();
}
$("graj").addEventListener("click", przelaczGraj);

function odswiezPrzyciskGraj() {
  const p = $("wideo").paused;
  $("graj").innerHTML = ikona(p ? "graj" : "pauza");
  $("graj").title = p ? "Odtwórz (spacja)" : "Pauza (spacja)";
}

const procent = (t) => (dlugosc ? (t / dlugosc) * 100 : 0);

function odswiezGlowice() {
  const t = $("wideo").currentTime;
  $("os-glowica").style.left = `${procent(t)}%`;
  for (const s of sciezkiGlosu) s.pole.querySelector(".fala-glowica").style.left = `${procent(t)}%`;
  $("czas").textContent = `${formatCzas(t)} / ${formatCzas(dlugosc)}`;
  $("czas-teraz").textContent = formatCzas(t);
  $("czas-calosc").textContent = formatCzas(dlugosc);
  odswiezWidocznoscRozmyc();
}

function przyciete() {
  return zakres.start > 0.05 || zakres.koniec < dlugosc - 0.05;
}

function odswiezEdytor() {
  $("uchwyt-start").style.left = `${procent(zakres.start)}%`;
  $("uchwyt-koniec").style.left = `${procent(zakres.koniec)}%`;
  $("os-zakres").style.left = `${procent(zakres.start)}%`;
  $("os-zakres").style.width = `${procent(zakres.koniec - zakres.start)}%`;
  $("uchwyt-start").setAttribute("aria-valuetext", formatCzas(zakres.start));
  $("uchwyt-koniec").setAttribute("aria-valuetext", formatCzas(zakres.koniec));
  const dl = zakres.koniec - zakres.start;
  // Długość fragmentu w panelu („9,2 s z 20 s”) i czasy w dymkach nad uchwytami
  $("zakres-tekst").replaceChildren(`${sekundy(dl)} s`, Object.assign(document.createElement("small"), {
    textContent: przyciete() ? `z ${sekundy(dlugosc)} s` : "cały klip",
  }));
  $("czas-start").textContent = formatCzas(zakres.start);
  $("czas-koniec").textContent = formatCzas(zakres.koniec);
  $("os").classList.toggle("przyciete", przyciete());
  // Dokładne cięcie ma znaczenie tylko bez kompresji i kadru (one i tak kodują od nowa)
  $("dokladnie-wiersz").hidden = !przyciete() || rozmiarDocelowy !== null || !!kadr;
  $("okno-odtwarzacza").classList.toggle("animacja", animacja());
  for (const b of $("formaty").children) {
    b.classList.toggle("wybrany", b.dataset.format === formatZapisu);
    b.setAttribute("aria-checked", b.dataset.format === formatZapisu);
  }
  const webp = $("formaty").querySelector('[data-format="webp"]');
  webp.disabled = !infoKlipu.webp;
  if (!infoKlipu.webp) webp.title = "Ten ffmpeg nie umie zapisać WebP";
  $("format-uwaga").textContent = animacja() ? `Zapętlony, bez dźwięku, najwyżej ${ANIMACJA_MAX} s` : "";
  $("kadruj").setAttribute("aria-pressed", kadrowanie);
  $("rozmyj").setAttribute("aria-pressed", rozmywanie);
  for (const b of $("proporcje").querySelectorAll("[data-proporcje]")) b.classList.toggle("wybrany", !!kadr && Number(b.dataset.proporcje) === proporcjeKadru);
  $("kadr-usun").classList.toggle("wybrany", !kadr);

  // Rozmiary większe od (przyciętego) oryginału nie mają sensu; GIF / WebP: bez limitu albo do 10 MB
  const szacunek = animacja() ? Infinity : odtwarzany ? odtwarzany.rozmiar * (dlugosc ? dl / dlugosc : 1) : 0;
  if (rozmiarDocelowy !== null && rozmiarDocelowy * 1e6 >= szacunek) rozmiarDocelowy = null;
  const kontener = $("rozmiary");
  kontener.replaceChildren();
  for (const mb of animacja() ? [null, 10] : ROZMIARY) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "segment" + (mb === rozmiarDocelowy ? " wybrany" : "");
    b.textContent = mb === null ? (animacja() ? "Bez limitu" : "Bez zmian") : animacja() ? "Do 10 MB (Discord)" : `${mb} MB`;
    if (mb !== null && mb * 1e6 >= szacunek) {
      b.disabled = true;
      b.title = `Plik ma już ${formatMB(szacunek)}`;
    }
    b.addEventListener("click", () => {
      rozmiarDocelowy = mb;
      odswiezEdytor();
    });
    kontener.append(b);
  }

  // Zmieniona wersja MP4 zastępuje oryginał, chyba że zaznaczono „Zachowaj oryginał”
  $("zachowaj-wiersz").hidden = !zmiany() || animacja();
  $("opcje-rozwijane").hidden = $("dokladnie-wiersz").hidden && $("zachowaj-wiersz").hidden;
  $("cofnij-edycje").disabled = eksportTrwa || (!zmiany() && !$("zachowaj").checked);
  odswiezListyPanelu();

  const b = $("eksportuj");
  const zaDlugi = animacja() && dl > ANIMACJA_MAX + 0.05;
  if (animacja()) b.textContent = `Zapisz jako ${formatZapisu.toUpperCase()}`;
  else if (rozmiarDocelowy !== null) b.textContent = `Zapisz jako ${rozmiarDocelowy} MB`;
  else if (kadr) b.textContent = "Zapisz wykadrowany";
  else if (przyciete()) b.textContent = "Zapisz przycięty";
  else if (rozmycia.length) b.textContent = "Zapisz z rozmyciem";
  else if (bezJednejSciezki() && !wyciszenia.length) b.textContent = `Zapisz bez ${bezJednejSciezki()}`;
  else if (glosnosciZmienione()) b.textContent = "Zapisz z nową głośnością";
  else if (wyciszenia.length) b.textContent = "Zapisz ze ściszeniem";
  else b.textContent = "Zapisz";
  b.disabled = eksportTrwa || !zmiany() || zaDlugi;
  if (!eksportTrwa) {
    $("eksport-info").textContent = zaDlugi
      ? `${formatZapisu.toUpperCase()} może mieć najwyżej ${ANIMACJA_MAX} s — przytnij zaznaczenie`
      : b.disabled
        ? "Zmień coś w klipie, żeby zapisać nową wersję."
        : !animacja() && !$("zachowaj").checked
          ? "Oryginał pójdzie do Kosza."
          : "";
  }
  // GIF / WebP nie mają dźwięku
  $("sciezki-dzwieku").hidden = !sciezkiGlosu.length || animacja();
  $("pasy-rozmyc").hidden = !rozmycia.length;
  odswiezZakresSciezek();
  ulozWyciszenia();
  ulozPasyRozmyc();
  ustawGlosnoscNaZywo();
  odswiezGlowice();
  zapamietajEdycjeZaChwile();
}

// Sekundy z jednym miejscem po przecinku: „9,2”
const sekundy = (t) => (Math.round(t * 10) / 10).toFixed(1).replace(".", ",");

// Uchwyty i klikanie w oś
function czasZPozycji(clientX) {
  const r = $("os").getBoundingClientRect();
  return Math.min(Math.max((clientX - r.left) / r.width, 0), 1) * dlugosc;
}

function przesun(ktory, t) {
  const min = 0.5;
  // GIF / WebP: zaznaczenie najwyżej 15 s (krótsze — dowolnie)
  const max = animacja() ? ANIMACJA_MAX : Infinity;
  if (ktory === "start") zakres.start = Math.min(Math.max(t, 0, zakres.koniec - max), zakres.koniec - min);
  else zakres.koniec = Math.max(Math.min(t, dlugosc, zakres.start + max), zakres.start + min);
  $("wideo").currentTime = ktory === "start" ? zakres.start : Math.max(zakres.koniec - 0.05, zakres.start);
  odswiezEdytor();
}

for (const [id, ktory] of [["uchwyt-start", "start"], ["uchwyt-koniec", "koniec"]]) {
  const u = $(id);
  u.addEventListener("pointerdown", (e) => {
    e.stopPropagation();
    u.setPointerCapture(e.pointerId);
    $("wideo").pause();
    const ruch = (m) => przesun(ktory, czasZPozycji(m.clientX));
    u.addEventListener("pointermove", ruch);
    u.addEventListener("pointerup", () => u.removeEventListener("pointermove", ruch), { once: true });
  });
  u.addEventListener("keydown", (e) => {
    const krok = e.shiftKey ? 1 : 0.1;
    if (e.key === "ArrowLeft") przesun(ktory, zakres[ktory] - krok);
    else if (e.key === "ArrowRight") przesun(ktory, zakres[ktory] + krok);
    else return;
    e.preventDefault();
  });
}

$("os").addEventListener("pointerdown", (e) => {
  const os = $("os");
  os.setPointerCapture(e.pointerId);
  const idz = (m) => {
    $("wideo").currentTime = Math.min(Math.max(czasZPozycji(m.clientX), zakres.start), zakres.koniec);
    odswiezGlowice();
  };
  idz(e);
  os.addEventListener("pointermove", idz);
  os.addEventListener("pointerup", () => os.removeEventListener("pointermove", idz), { once: true });
});

$("ustaw-start").addEventListener("click", () => przesun("start", $("wideo").currentTime));
$("ustaw-koniec").addEventListener("click", () => przesun("koniec", $("wideo").currentTime));

// Skala czasu pod osią: kilka równych kresek z czasem (0:00, 0:05, 0:10…)
function ulozSkale() {
  const el = $("skala-czasu");
  el.replaceChildren();
  if (!dlugosc) return;
  const szer = $("os").clientWidth || 600;
  const krok = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600].find((k) => (szer * k) / dlugosc >= 70) || 3600;
  for (let t = 0; t <= dlugosc + 0.001; t += krok) {
    const n = document.createElement("span");
    n.textContent = formatCzas(t);
    n.style.left = `${procent(t)}%`;
    el.append(n);
  }
}
new ResizeObserver(ulozSkale).observe($("os"));

// Prędkość odtwarzania (0,5× / 1× / 2×); dźwięk na żywo idzie za nią (synchronizujDzwiek)
function ustawPredkosc(p) {
  $("wideo").playbackRate = p;
  for (const b of $("predkosci").children) b.classList.toggle("wybrany", Number(b.dataset.predkosc) === p);
}
for (const b of $("predkosci").children) b.addEventListener("click", () => ustawPredkosc(Number(b.dataset.predkosc)));

// Poprzedni / następny klip z listy (tylko te, które przechodzą przez filtry biblioteki)
function klipyEdytora() {
  return kolejnosc.filter((k) => pasuje(k));
}

function odswiezNawigacje() {
  const lista = klipyEdytora();
  const i = odtwarzany ? lista.findIndex((k) => k.sciezka === odtwarzany.sciezka) : -1;
  $("nawigacja-klipow").hidden = i < 0 || lista.length < 2;
  $("numer-klipu").textContent = `${i + 1} / ${lista.length}`;
  $("poprzedni-klip").disabled = i <= 0;
  $("nastepny-klip").disabled = i < 0 || i >= lista.length - 1;
}

function klipObok(kierunek) {
  const lista = klipyEdytora();
  const i = odtwarzany ? lista.findIndex((k) => k.sciezka === odtwarzany.sciezka) : -1;
  const cel = lista[i + kierunek];
  if (i >= 0 && cel) odtworz(cel);
}
$("poprzedni-klip").innerHTML = ikona("wstecz");
$("nastepny-klip").innerHTML = ikona("dalej");
$("poprzedni-klip").addEventListener("click", () => klipObok(-1));
$("nastepny-klip").addEventListener("click", () => klipObok(1));
$("zachowaj").addEventListener("change", () => odswiezEdytor());
$("resetuj").addEventListener("click", () => {
  zakres = { start: 0, koniec: dlugosc };
  odswiezEdytor();
});

// Zapis (przycięcie i/lub kompresja)
listen("postep", (e) => {
  if (!eksportTrwa || $("odtwarzacz").hidden) return;
  const p = Math.round(e.payload * 100);
  $("postep-pasek").style.width = `${p}%`;
  $("eksport-info").textContent = `Zapisuję… ${p}%`;
});

// ---------- Edytor: ścieżki dźwięku (Gra / Discord i reszta / Mikrofon albo jedna) ----------
// Każda ścieżka to wykres głośności na osi czasu klipu, z poziomą linią głośności (0–200%).
// Linię przeciąga się w górę i w dół, a zmianę słychać od razu (patrz „głośność słychać od razu”).
// Wykres stoi w miejscu: głośność zmienia jego jasność (0% = blady, 200% = najjaśniejszy) i tylko
// odrobinę wysokość słupków.
// Każdy wpis: { nazwa, glosnosc (0..2), przed (głośność sprzed wyciszenia), fala (0–255 albo null), el, … }
let sciezkiGlosu = [];
const KUBELKI_FALI = 800;

// Ścieżki do edycji: klip z osobnymi ścieżkami ma najpierw miks (nr 0), a potem każdą osobno —
// Gra i Mikrofon, od 1.4.5 też „Discord i reszta”. Nazwy bierzemy z pliku; starsze pliki bez nazw
// dostają domyślne. Każdy wpis: { nr (numer ścieżki w pliku), nazwa, ikona }.
function opisySciezek(info) {
  const n = info.sciezki_audio || 0;
  if (n < 3) return n >= 1 ? [{ nr: 0, nazwa: "Dźwięk", ikona: "glosnik" }] : [];
  const domyslne = n === 3 ? ["Gra", "Mikrofon"] : ["Gra", "Discord i reszta", "Mikrofon"];
  return Array.from({ length: n - 1 }, (_, i) => {
    const nazwa = (info.nazwy_sciezek || [])[i + 1] || domyslne[i] || `Ścieżka ${i + 1}`;
    const ikona = /mikrofon/i.test(nazwa) ? "mikrofon" : /discord|reszta/i.test(nazwa) ? "sluchawki" : "glosnik";
    return { nr: i + 1, nazwa, ikona };
  });
}

// Wyciszona dokładnie jedna z kilku ścieżek, reszta bez zmian: co wypada („mojego głosu”, „Discorda”…)
function bezJednejSciezki() {
  if (sciezkiGlosu.length < 2) return "";
  const zero = sciezkiGlosu.filter((s) => s.glosnosc === 0);
  if (zero.length !== 1 || sciezkiGlosu.some((s) => s.glosnosc !== 0 && s.glosnosc !== 1)) return "";
  const { ikonaNazwa, nazwa } = zero[0];
  return ikonaNazwa === "mikrofon" ? "mojego głosu" : ikonaNazwa === "sluchawki" ? "Discorda i reszty" : nazwa === "Gra" ? "dźwięku gry" : nazwa;
}

async function przygotujGlosnosc(klip) {
  const kont = $("sciezki-dzwieku");
  kont.replaceChildren();
  sciezkiGlosu = [];
  let info = { sciezki_audio: 1, fps: 0, szerokosc: 0, wysokosc: 0, webp: false };
  try {
    info = await invoke("info_klipu", { sciezka: klip.sciezka });
  } catch {}
  if (odtwarzany !== klip) return;
  infoKlipu = info;
  ulozZnaczniki();
  // Gdy podgląd nie zna długości (kodek nieobsługiwany przez WebView), bierzemy ją z pliku
  if (!dlugosc && info.dlugosc) {
    dlugosc = info.dlugosc;
    zakres = zakresStartowy();
  }
  const opisy = opisySciezek(info);
  const moje = opisy.map(({ nazwa, ikona: ikonaNazwa }) => {
    const s = { nazwa, ikonaNazwa, glosnosc: 1, przed: 1, fala: null };
    s.el = document.createElement("div");
    s.el.className = "sciezka";
    s.el.innerHTML =
      `<div class="sciezka-opis"><span>${nazwa}</span><button type="button" class="wycisz"></button></div>` +
      `<div class="fala" role="slider" tabindex="0" aria-valuemin="0" aria-valuemax="200" aria-label="Głośność: ${nazwa} (przeciągnij w górę lub w dół, strzałki ↑ ↓)" title="Wycisz: klik początek i koniec">` +
      `<canvas></canvas><div class="fala-poza"></div><div class="fala-poza"></div><div class="fala-glowica"></div>` +
      `<div class="fala-linia"><span class="fala-procent"></span></div></div><div></div>`;
    s.pole = s.el.querySelector(".fala");
    s.plotno = s.el.querySelector("canvas");
    s.linia = s.el.querySelector(".fala-linia");
    s.wycisz = s.el.querySelector(".wycisz");
    s.wycisz.addEventListener("click", () => ustawGlosnosc(s, s.glosnosc === 0 ? s.przed : 0));
    podepnijFale(s);
    kont.append(s.el);
    return s;
  });
  sciezkiGlosu = moje;
  przywrocEdycje();
  odswiezEdytor();
  ulozSciezki();
  odswiezSciezki();
  przygotujDzwiekNaZywo(klip, info);
  // Wykresy dochodzą po chwili (ffmpeg musi przejść przez dźwięk klipu); bez nich zostaje sama linia głośności
  moje.forEach(async (s, i) => {
    try {
      const fala = await invoke("fala_dzwieku", { sciezka: klip.sciezka, nr: opisy[i].nr, kubelki: KUBELKI_FALI });
      if (odtwarzany !== klip || !fala) return;
      s.fala = Array.from(fala);
      rysujFale(s);
    } catch {}
  });
}

function ustawGlosnosc(s, v) {
  // Co 5%, od 0 do 200%
  s.glosnosc = Math.min(Math.max(Math.round(v * 20) / 20, 0), 2);
  if (s.glosnosc > 0) s.przed = s.glosnosc;
  odswiezSciezki();
  odswiezEdytor();
}

// Połowa wysokości etykiety z procentem (.fala-procent: 16 px wiersza + 2 px odstępów)
const POL_ETYKIETY = 9;

function odswiezSciezki() {
  for (const s of sciezkiGlosu) {
    const p = Math.round(s.glosnosc * 100);
    s.linia.style.bottom = `${p / 2}%`;
    // Etykieta siedzi na linii, a przy brzegach płynnie zsuwa się do środka wykresu (dawniej przeskakiwała
    // nad linię poniżej 45% i pod linię powyżej 165%)
    const h = s.pole.clientHeight || 44;
    const y = (h * p) / 200;
    const srodek = Math.min(Math.max(y, POL_ETYKIETY + 1), h - POL_ETYKIETY - 1);
    s.linia.firstChild.style.top = `${y - srodek - POL_ETYKIETY}px`;
    s.linia.firstChild.textContent = `${p}%`;
    s.pole.setAttribute("aria-valuenow", p);
    s.pole.setAttribute("aria-valuetext", p === 0 ? "wyciszona" : `${p}%`);
    s.el.classList.toggle("wyciszona", p === 0);
    s.wycisz.innerHTML = ikona(p === 0 ? (s.ikonaNazwa === "mikrofon" ? "mikrofonWyl" : "glosnikWyl") : s.ikonaNazwa);
    s.wycisz.title = p === 0 ? `Włącz: ${s.nazwa}` : `Wycisz: ${s.nazwa}`;
    s.wycisz.setAttribute("aria-label", s.wycisz.title);
    rysujFale(s);
  }
}

// Jasność słupków wykresu dla głośności 0..2: 0% blado (ale dalej widać, gdzie jest dźwięk), 100% jak
// dawniej, 200% najjaśniej
const jasnoscFali = (g) => (g <= 1 ? 0.16 + 0.34 * g : 0.5 + 0.35 * (g - 1));
// Jaką część wysokości pola zajmuje najgłośniejszy słupek: głośność rusza wykresem tylko odrobinę
// (po 8% wysokości na każde 100%), żeby było widać kierunek zmiany
const wysokoscFali = (g) => 0.54 + 0.08 * g;

// Wykres: słupki od dołu. Nie rośnie razem z linią głośności — zmienia głównie jasność
function rysujFale(s) {
  const c = s.plotno;
  const dpr = window.devicePixelRatio || 1;
  const [w, h] = [c.clientWidth, c.clientHeight];
  if (!w || !h) return;
  if (c.width !== Math.round(w * dpr) || c.height !== Math.round(h * dpr)) {
    c.width = Math.round(w * dpr);
    c.height = Math.round(h * dpr);
  }
  const g = c.getContext("2d");
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  g.clearRect(0, 0, w, h);
  if (!s.fala) return;
  g.fillStyle = `rgba(255, 255, 255, ${jasnoscFali(s.glosnosc).toFixed(3)})`;
  const skala = wysokoscFali(s.glosnosc) * h;
  const krok = 3;
  for (let x = 0; x < w; x += krok) {
    // Najgłośniejsze miejsce z kawałka klipu pod tym słupkiem
    const od = Math.floor((x / w) * s.fala.length);
    const ile = Math.max(1, Math.ceil((krok / w) * s.fala.length));
    let szczyt = 0;
    for (let i = od; i < od + ile && i < s.fala.length; i++) szczyt = Math.max(szczyt, s.fala[i]);
    // Pierwiastek, żeby ciche dźwięki (rozmowa, kroki) też było widać
    const wys = Math.sqrt(szczyt / 255) * skala;
    if (wys >= 0.5) g.fillRect(x, h - wys, krok - 1, wys);
  }
}

// Przeciąganie w górę / w dół = głośność, w bok = zaznaczenie fragmentu do ściszenia (okienko z suwakiem);
// samo kliknięcie = przewinięcie w to miejsce klipu.
// Linia rusza z miejsca, w którym stoi, i idzie o tyle, o ile ruszy się myszka — niezależnie od tego,
// gdzie na ścieżce złapano. Dawniej skakała pod kursor (złapanie przy górnej krawędzi od razu dawało
// prawie 200%), a każde przesunięcie się układu okna w trakcie ciągnięcia zmieniało głośność.
function podepnijFale(s) {
  const pole = s.pole;
  pole.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    pole.setPointerCapture(e.pointerId);
    // Wysokość pola = 200%; mierzona raz, na początku
    const r = pole.getBoundingClientRect();
    const wysokosc = r.height || 44;
    const g0 = s.glosnosc;
    let y0 = e.clientY;
    const x0 = e.clientX;
    let ciagnie = null; // "glosnosc" (w pionie) albo "fragment" (w poziomie)
    let zaznaczenie = null;
    const czasX = (x) => Math.min(Math.max((x - r.left) / r.width, 0), 1) * dlugosc;
    const ruch = (m) => {
      if (!ciagnie) {
        const [dx, dy] = [Math.abs(m.clientX - x0), Math.abs(m.clientY - y0)];
        if (Math.max(dx, dy) < 3) return;
        // Ruch liczymy od chwili, gdy przeciąganie się zaczęło, żeby linia nie drgnęła o te 3 px
        ciagnie = dx > dy && dlugosc && !animacja() ? "fragment" : "glosnosc";
        y0 = m.clientY;
        if (ciagnie === "fragment") {
          zamknijOkienkoWyciszenia();
          zaznaczenie = document.createElement("div");
          zaznaczenie.className = "fala-zaznaczenie";
          pole.insertBefore(zaznaczenie, pole.querySelector(".fala-glowica"));
        }
      }
      if (ciagnie === "glosnosc") return ustawGlosnosc(s, g0 + ((y0 - m.clientY) / wysokosc) * 2);
      const [a, b] = [czasX(x0), czasX(m.clientX)].sort((p, q) => p - q);
      zaznaczenie.style.left = `${procent(a)}%`;
      zaznaczenie.style.width = `${procent(b - a)}%`;
      zaznaczenie.dataset.od = a;
      zaznaczenie.dataset.koniec = b;
    };
    const koniec = (k) => {
      pole.removeEventListener("pointermove", ruch);
      pole.removeEventListener("pointerup", koniec);
      pole.removeEventListener("pointercancel", koniec);
      if (ciagnie === "fragment") {
        // Przeciągnięcie w bok od razu wycisza zaznaczony kawałek (bez okienka; kliknięcie w żółte pole
        // otwiera suwak, gdy ma być tylko ciszej)
        const [od, doo] = [Number(zaznaczenie.dataset.od), Number(zaznaczenie.dataset.koniec)];
        zaznaczenie.remove();
        if (k.type === "pointerup" && doo - od >= 0.1) dodajWyciszenie(sciezkiGlosu.indexOf(s), od, doo);
        return;
      }
      if (ciagnie || k.type !== "pointerup" || !dlugosc) return;
      const t = czasX(k.clientX);
      $("wideo").currentTime = Math.min(Math.max(t, zakres.start), Math.max(zakres.koniec - 0.05, zakres.start));
      odswiezGlowice();
      // Kliknięcie stawia żółtą kreskę (początek), drugie kliknięcie na tej samej ścieżce — koniec
      kliknijWyciszenie(sciezkiGlosu.indexOf(s), t);
    };
    pole.addEventListener("pointermove", ruch);
    pole.addEventListener("pointerup", koniec);
    pole.addEventListener("pointercancel", koniec);
  });
  pole.addEventListener("dblclick", () => {
    usunKreskeWyciszenia(); // dwuklik to powrót do 100%, nie początek wyciszenia
    ustawGlosnosc(s, 1);
  });
  // Prawy przycisk przy żółtej kresce (przypadkowe kliknięcie): menu z „Usuń”
  pole.addEventListener("contextmenu", (e) => {
    const k = kreskaWyciszenia;
    if (!k || sciezkiGlosu[k.sciezka] !== s) return;
    const r = pole.getBoundingClientRect();
    if (Math.abs(e.clientX - (r.left + (procent(k.t) / 100) * r.width)) > 8) return;
    e.preventDefault();
    e.stopPropagation();
    otworzMenu(e.clientX, e.clientY, [["kosz", "Usuń", usunKreskeWyciszenia]]);
  });
  pole.addEventListener("keydown", (e) => {
    if (e.key === "ArrowUp") ustawGlosnosc(s, s.glosnosc + 0.05);
    else if (e.key === "ArrowDown") ustawGlosnosc(s, s.glosnosc - 0.05);
    else if (e.key === "Home") ustawGlosnosc(s, 1);
    else return;
    e.preventDefault();
  });
}

// Wykresy leżą dokładnie pod osią czasu: ta sama lewa krawędź i szerokość
// (zmienne są na całej lewej kolumnie: tak samo leżą skala czasu i paski rozmyć)
function ulozSciezki() {
  const kont = $("sciezki-dzwieku");
  const os = $("os").getBoundingClientRect();
  const k = $("studio-lewa").getBoundingClientRect();
  const styl = getComputedStyle($("studio-lewa"));
  const lewa = k.left + parseFloat(styl.paddingLeft || 0) + parseFloat(styl.borderLeftWidth || 0);
  if (!os.width || !k.width) return;
  $("studio-lewa").style.setProperty("--lewo", `${os.left - lewa}px`);
  $("studio-lewa").style.setProperty("--szer", `${os.width}px`);
  if (kont.hidden) return;
  for (const s of sciezkiGlosu) rysujFale(s);
}
new ResizeObserver(ulozSciezki).observe($("os"));

// Przygaszenie poza zaznaczonym fragmentem i głowica odtwarzania na ścieżkach
function odswiezZakresSciezek() {
  for (const s of sciezkiGlosu) {
    const [lewa, prawa] = s.pole.querySelectorAll(".fala-poza");
    Object.assign(lewa.style, { left: "0", width: `${procent(zakres.start)}%` });
    Object.assign(prawa.style, { left: `${procent(zakres.koniec)}%`, right: "0" });
  }
}

const glosnosci = () => sciezkiGlosu.map((s) => s.glosnosc);
const glosnosciZmienione = () => glosnosci().some((g) => g !== 1);
const zmiany = () =>
  przyciete() || rozmiarDocelowy !== null || glosnosciZmienione() || !!kadr || animacja() || wyciszenia.length > 0 || rozmycia.length > 0;

function biezaceZlecenie() {
  return {
    start: zakres.start,
    koniec: zakres.koniec,
    przyciete: przyciete(),
    dokladnie: $("dokladnie").checked,
    rozmiar_mb: rozmiarDocelowy,
    zastap: zmiany() && !animacja() && !$("zachowaj").checked,
    // GIF / WebP są bez dźwięku
    glosnosci: glosnosciZmienione() && !animacja() ? glosnosci() : [],
    kadr: kadr && { x: Math.round(kadr.x), y: Math.round(kadr.y), szer: Math.round(kadr.szer), wys: Math.round(kadr.wys) },
    format: formatZapisu,
    wyciszenia: animacja() ? [] : wyciszenia.map((w) => ({ sciezka: w.sciezka, od: w.od, koniec: w.koniec, glosnosc: w.glosnosc })),
    rozmycia: rozmycia.map((r) => ({
      x: Math.round(r.x), y: Math.round(r.y), szer: Math.round(r.szer), wys: Math.round(r.wys), od: r.od, koniec: r.koniec,
    })),
  };
}

// ---------- Edytor: panel po prawej (układ „Studio”, 1.5.8) ----------
// Fragment, ściszone fragmenty, rozmycia, format, rozmiar, kadr i przełączniki leżą na stałe w panelu,
// a „Zapisz” jest na jego dole — widać go zawsze, bez przewijania.

// Napis obok „Zapisz” ma najwyżej dwie linie — cały tekst (np. dłuższy błąd) jest w podpowiedzi po najechaniu
new MutationObserver(() => {
  const el = $("eksport-info");
  if (el.title !== el.textContent) el.title = el.textContent;
}).observe($("eksport-info"), { childList: true, characterData: true, subtree: true });

$("cofnij-edycje").innerHTML = zIkona("odswiez", "Cofnij wszystko");
$("cofnij-edycje").title = "Jeden krok: Ctrl+Z";
$("cofnij-edycje").addEventListener("click", () => {
  if (eksportTrwa) return;
  zamknijOkienkoWyciszenia();
  // Wybrany format (GIF / WebP) zostaje: „Cofnij wszystko” cofa zmiany klipu, a nie to, w czym go zapisać
  // (wcześniej wracał MP4 i kolejny zapis po zmianie długości wychodził jako MP4 zamiast WebP).
  // Dopiero gdy poza formatem nie ma już czego cofać, kolejne kliknięcie wraca też do MP4.
  // (zakres zaokrąglony: odtwarzacz ustawia czas z dokładnością do klatki)
  const stan = () => JSON.stringify([Math.round(zakres.start * 10), Math.round(zakres.koniec * 10), glosnosci(), kadr, wyciszenia, rozmycia, rozmiarDocelowy, $("zachowaj").checked]);
  const przed = stan();
  zakres = { start: 0, koniec: dlugosc };
  for (const s of sciezkiGlosu) {
    s.glosnosc = 1;
    s.przed = 1;
  }
  kadr = null;
  kadrowanie = false;
  wyciszenia = [];
  kreskaWyciszenia = null;
  rozmycia = [];
  rozmywanie = false;
  wybraneRozmycie = -1;
  rozmiarDocelowy = null;
  $("zachowaj").checked = false;
  if (animacja()) {
    przytnijDoAnimacji(true);
    if (stan() === przed) {
      formatZapisu = "mp4";
      zakres = { start: 0, koniec: dlugosc };
    } else dymek(`Format ${formatZapisu.toUpperCase()} zostaje — kliknij jeszcze raz, żeby wrócić do MP4`);
  }
  odswiezSciezki();
  ulozKadr();
  ulozRozmycia();
  odswiezEdytor();
});

// Listy ściszeń i rozmyć w panelu: wiersz z opisem i ✕
function wierszListy(znak, tytul, opis, usun, wybierz, wybrany = false) {
  const w = document.createElement("div");
  w.className = "wiersz-listy" + (wybrany ? " wybrany" : "");
  const z = document.createElement("span");
  z.className = `znak ${znak}`;
  const t = document.createElement("span");
  t.className = "wiersz-tekst";
  const b = document.createElement("b");
  b.textContent = tytul;
  t.append(b, ` ${opis}`);
  const x = document.createElement("button");
  x.type = "button";
  x.className = "usun-z-listy";
  x.innerHTML = ikona("zamknij");
  x.title = `Usuń: ${tytul}`;
  x.setAttribute("aria-label", x.title);
  x.addEventListener("click", (e) => {
    e.stopPropagation();
    usun();
  });
  w.append(z, t, x);
  if (wybierz) w.addEventListener("click", wybierz);
  return w;
}

const nazwaSciezki = (i) => (i === null ? "Wszystkie ścieżki" : sciezkiGlosu[i]?.nazwa || "Dźwięk");
const czasFragmentu = (od, koniec) => `${formatCzasDokladny(od)} – ${formatCzasDokladny(koniec)}`;
// „0:05,0” — czas z dziesiątą częścią sekundy
const formatCzasDokladny = (t) => {
  const d = Math.round(Math.max(t, 0) * 10);
  return `${formatCzas(Math.floor(d / 10))},${d % 10}`;
};
const calyKlip = (r) => r.od <= 0.01 && r.koniec >= dlugosc - 0.01;

function odswiezListyPanelu() {
  const bezDzwieku = animacja() || !sciezkiGlosu.length;
  $("sekcja-wyciszen").hidden = !wyciszenia.length || bezDzwieku;
  $("lista-wyciszen").replaceChildren(
    ...wyciszenia.map((w, i) =>
      wierszListy("zolty", nazwaSciezki(w.sciezka), `${czasFragmentu(w.od, w.koniec)} · ${Math.round(w.glosnosc * 100)}%`, () => usunWyciszenie(i)),
    ),
  );
  $("sekcja-rozmyc").hidden = !rozmycia.length && !rozmywanie;
  $("lista-rozmyc").replaceChildren(
    ...rozmycia.map((r, i) =>
      wierszListy(
        "bialy",
        `Rozmycie ${i + 1}`,
        calyKlip(r) ? "cały klip" : czasFragmentu(r.od, r.koniec),
        () => usunRozmycie(i),
        () => wybierzRozmycie(i),
        i === wybraneRozmycie,
      ),
    ),
  );
  $("podpowiedz-rozmycia").hidden = !rozmywanie || rozmycia.length > 0;
}

// ---------- Edytor: ściszanie fragmentu ścieżki ----------
// Przeciągnięcie w bok po wykresie ścieżki zaznacza fragment, a okienko nad nim pyta, o ile go ściszyć
// (suwak 0–100%). Ściszony fragment to żółte pole w paski na ścieżce: brzegi da się przeciągać, kliknięcie
// otwiera okienko jeszcze raz, ✕ usuwa. Słychać to od razu (ustawGlosnoscNaZywo), a zapis ścisza tylko tę ścieżkę.

let edycjaWyciszenia = null; // { sciezka, od, koniec, indeks (null = nowe) } — co pokazuje okienko

function otworzOkienkoWyciszenia(e, nad) {
  edycjaWyciszenia = e;
  const w = e.indeks === null ? null : wyciszenia[e.indeks];
  $("wyciszenie-opis").textContent = `${nazwaSciezki(e.sciezka)} · ${czasFragmentu(e.od, e.koniec)} (${sekundy(e.koniec - e.od)} s)`;
  $("wyciszenie-suwak").value = String(Math.round((w ? w.glosnosc : 0) * 100));
  odswiezSuwakWyciszenia();
  $("wyciszenie-usun").hidden = !w;
  $("wyciszenie-wszystkie").hidden = sciezkiGlosu.length < 2 || e.sciezka === null;
  const o = $("okienko-wyciszenia");
  o.hidden = false;
  // Nad zaznaczeniem, na środku; przy brzegach okna dosunięte do środka
  const r = nad.getBoundingClientRect();
  const { width, height } = o.getBoundingClientRect();
  const x = Math.min(Math.max(r.left + r.width / 2 - width / 2, 8), innerWidth - width - 8);
  const y = r.top - height - 10 >= 48 ? r.top - height - 10 : Math.min(r.bottom + 10, innerHeight - height - 8);
  Object.assign(o.style, { left: `${x}px`, top: `${y}px` });
  $("wyciszenie-suwak").focus();
}

function zamknijOkienkoWyciszenia() {
  $("okienko-wyciszenia").hidden = true;
  edycjaWyciszenia = null;
  for (const z of document.querySelectorAll(".fala-zaznaczenie")) z.remove();
}

function odswiezSuwakWyciszenia() {
  const p = Number($("wyciszenie-suwak").value);
  $("wyciszenie-procent").textContent = p === 0 ? "0% · cisza" : `${p}%`;
  $("wyciszenie-suwak").style.setProperty("--wypelnienie", `${p}%`);
}

function zastosujWyciszenie(naWszystkich = false) {
  const e = edycjaWyciszenia;
  if (!e) return;
  const glosnosc = Number($("wyciszenie-suwak").value) / 100;
  const nowe = { sciezka: naWszystkich ? null : e.sciezka, od: e.od, koniec: e.koniec, glosnosc };
  if (e.indeks === null) wyciszenia.push(nowe);
  else wyciszenia[e.indeks] = nowe;
  // 100% = bez ściszenia
  if (glosnosc >= 0.999) wyciszenia.splice(e.indeks === null ? wyciszenia.length - 1 : e.indeks, 1);
  zamknijOkienkoWyciszenia();
  odswiezEdytor();
}

function usunWyciszenie(i) {
  wyciszenia.splice(i, 1);
  zamknijOkienkoWyciszenia();
  odswiezEdytor();
}

$("wyciszenie-suwak").addEventListener("input", odswiezSuwakWyciszenia);
$("wyciszenie-zastosuj").addEventListener("click", () => zastosujWyciszenie());
$("wyciszenie-wszystkie").addEventListener("click", () => zastosujWyciszenie(true));
$("wyciszenie-usun").addEventListener("click", () => edycjaWyciszenia && usunWyciszenie(edycjaWyciszenia.indeks));
$("okienko-wyciszenia").addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    e.preventDefault();
    zastosujWyciszenie();
  }
});
// Kliknięcie obok okienka je zamyka (bez zmian)
document.addEventListener("pointerdown", (e) => {
  if (!$("okienko-wyciszenia").hidden && !e.target.closest("#okienko-wyciszenia")) zamknijOkienkoWyciszenia();
});

// Żółte pola na ścieżkach i kreski pod osią czasu
function ulozWyciszenia() {
  const bezDzwieku = animacja();
  $("os").querySelectorAll(".os-wyciszenie").forEach((z) => z.remove());
  sciezkiGlosu.forEach((s, i) => {
    s.pole.querySelectorAll(".wyciszenie").forEach((z) => z.remove());
    if (bezDzwieku) return;
    wyciszenia.forEach((w, n) => {
      if (w.sciezka !== null && w.sciezka !== i) return;
      const el = document.createElement("div");
      el.className = "wyciszenie" + (w.glosnosc === 0 ? " cisza" : "");
      el.style.left = `${procent(w.od)}%`;
      el.style.width = `${procent(w.koniec - w.od)}%`;
      el.title = `${nazwaSciezki(w.sciezka)}: ${Math.round(w.glosnosc * 100)}% od ${formatCzasDokladny(w.od)} do ${formatCzasDokladny(w.koniec)} — kliknij, żeby zmienić`;
      const napis = document.createElement("span");
      napis.className = "wyciszenie-napis";
      napis.textContent = (w.glosnosc === 0 ? "Cisza" : `${Math.round(w.glosnosc * 100)}%`);
      const x = document.createElement("button");
      x.type = "button";
      x.className = "wyciszenie-x";
      x.innerHTML = ikona("zamknij");
      x.title = "Usuń ściszenie";
      x.setAttribute("aria-label", x.title);
      x.addEventListener("pointerdown", (e) => e.stopPropagation());
      x.addEventListener("click", (e) => {
        e.stopPropagation();
        usunWyciszenie(n);
      });
      napis.append(x);
      el.append(napis);
      // W trakcie przeciągania pole tylko się przesuwa (przebudowa zgubiłaby przeciągany uchwyt)
      const polozenie = () => {
        el.style.left = `${procent(w.od)}%`;
        el.style.width = `${procent(w.koniec - w.od)}%`;
        napis.firstChild.textContent = (w.glosnosc === 0 ? "Cisza" : `${Math.round(w.glosnosc * 100)}%`);
        ustawGlosnoscNaZywo();
      };
      for (const strona of ["od", "koniec"]) {
        const u = document.createElement("span");
        u.className = `ucho ${strona === "od" ? "lewe" : "prawe"}`;
        u.addEventListener("pointerdown", (e) => ciagnijBrzeg(e, u, s.pole, w, strona, polozenie, odswiezEdytor));
        el.append(u);
      }
      el.addEventListener("pointerdown", (e) => e.stopPropagation());
      el.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        e.stopPropagation();
        otworzMenu(e.clientX, e.clientY, [["kosz", "Usuń", () => usunWyciszenie(n)]]);
      });
      el.addEventListener("click", (e) => {
        if (e.target.closest(".ucho, .wyciszenie-x")) return;
        otworzOkienkoWyciszenia({ sciezka: w.sciezka, od: w.od, koniec: w.koniec, indeks: n }, el);
      });
      s.pole.insertBefore(el, s.pole.querySelector(".fala-glowica"));
    });
  });
  ulozKreskeWyciszenia();
  if (bezDzwieku) return;
  for (const w of wyciszenia) {
    const k = document.createElement("div");
    k.className = "os-wyciszenie";
    k.style.left = `${procent(w.od)}%`;
    k.style.width = `${procent(w.koniec - w.od)}%`;
    $("os").append(k);
  }
}

// ---------- Wyciszanie kawałka: klik — klik albo przeciągnięcie (1.6.0) ----------
// Pierwsze kliknięcie w wykres ścieżki stawia żółtą kreskę, drugie na tej samej ścieżce tworzy wyciszony
// kawałek między nimi. Przypadkową kreskę usuwa prawy przycisk („Usuń”) albo Esc. Wyciszeń może być kilka;
// zachodzące na siebie wyciszenia tej samej ścieżki łączą się w jedno.
let kreskaWyciszenia = null; // { sciezka (numer w sciezkiGlosu), t (s klipu) }

function kliknijWyciszenie(i, t) {
  if (i < 0 || animacja()) return;
  const k = kreskaWyciszenia;
  if (k && k.sciezka === i && Math.abs(t - k.t) >= 0.1) {
    kreskaWyciszenia = null;
    dodajWyciszenie(i, Math.min(k.t, t), Math.max(k.t, t));
  } else {
    kreskaWyciszenia = { sciezka: i, t };
    ulozKreskeWyciszenia();
  }
}

function usunKreskeWyciszenia() {
  kreskaWyciszenia = null;
  ulozKreskeWyciszenia();
}

function dodajWyciszenie(i, od, koniec) {
  const w = { sciezka: i, od: Math.max(od, 0), koniec: Math.min(koniec, dlugosc), glosnosc: 0 };
  for (let n = wyciszenia.length - 1; n >= 0; n--) {
    const z = wyciszenia[n];
    if (z.sciezka !== i || z.glosnosc !== 0 || z.koniec < w.od || z.od > w.koniec) continue;
    w.od = Math.min(w.od, z.od);
    w.koniec = Math.max(w.koniec, z.koniec);
    wyciszenia.splice(n, 1);
  }
  wyciszenia.push(w);
  kreskaWyciszenia = null;
  zamknijOkienkoWyciszenia();
  odswiezEdytor();
}

function ulozKreskeWyciszenia() {
  for (const el of document.querySelectorAll(".kreska-wyciszenia")) el.remove();
  const k = kreskaWyciszenia;
  const s = k && sciezkiGlosu[k.sciezka];
  if (!s || animacja()) return;
  const el = document.createElement("div");
  el.className = "kreska-wyciszenia";
  el.style.left = `${procent(k.t)}%`;
  s.pole.insertBefore(el, s.pole.querySelector(".fala-glowica"));
}

// Przeciąganie brzegu fragmentu (ściszenia albo rozmycia) wzdłuż `pole` (cała szerokość = cały klip)
function ciagnijBrzeg(e, uchwyt, pole, obiekt, strona, poRuchu, naKoniec = poRuchu) {
  if (e.button !== 0) return;
  e.stopPropagation();
  e.preventDefault();
  uchwyt.setPointerCapture(e.pointerId);
  const r = pole.getBoundingClientRect();
  const ruch = (m) => {
    const t = Math.min(Math.max((m.clientX - r.left) / r.width, 0), 1) * dlugosc;
    if (strona === "od") obiekt.od = Math.min(t, obiekt.koniec - 0.2);
    else obiekt.koniec = Math.max(t, obiekt.od + 0.2);
    obiekt.od = Math.max(obiekt.od, 0);
    obiekt.koniec = Math.min(obiekt.koniec, dlugosc);
    $("wideo").currentTime = strona === "od" ? obiekt.od : obiekt.koniec;
    poRuchu();
  };
  const koniec = () => {
    uchwyt.removeEventListener("pointermove", ruch);
    uchwyt.removeEventListener("pointerup", koniec);
    uchwyt.removeEventListener("pointercancel", koniec);
    naKoniec();
  };
  uchwyt.addEventListener("pointermove", ruch);
  uchwyt.addEventListener("pointerup", koniec);
  uchwyt.addEventListener("pointercancel", koniec);
}

// Głośność ścieżki `i` w chwili `t`: suwak ścieżki razy ściszone fragmenty (brzegi łagodne, 20 ms — jak w zapisie)
function wzmocnienie(i, t) {
  let g = glosnosci()[i] ?? 1;
  for (const w of wyciszenia) {
    if (w.sciezka !== null && w.sciezka !== i) continue;
    const f = Math.min(Math.max(Math.min(t - w.od, w.koniec - t) / 0.02, 0), 1);
    g *= 1 - (1 - w.glosnosc) * f;
  }
  return g;
}

// ---------- Edytor: rozmycie prostokątem ----------
// Przycisk z kropelką (albo B) włącza rysowanie: przeciągnij po obrazie, żeby dodać prostokąt. Prostokąt
// przesuwa się za środek, rogi zmieniają rozmiar; kliknięcie obok chowa ramkę (zostaje samo rozmycie).
// Rozmycie jest mocne i gładkie, tylko w środku ramki — ta sama siła co w zapisie (edycja.rs: sila_rozmycia).
// Sekundy: biały pasek pod osią czasu (na start cały klip).

const silaRozmycia = (h) => Math.round(Math.max(h, 360) / 40);

function przelaczRozmywanie(wlacz = !rozmywanie) {
  if (wPelnym()) return;
  if (wlacz) ukryjWynik();
  if (wlacz && !wymiaryKlipu()[0]) return dymek("Rozmycie niedostępne");
  rozmywanie = wlacz;
  if (rozmywanie) {
    $("wideo").pause();
    if (kadrowanie) {
      kadrowanie = false;
      ulozKadr();
    }
  }
  ulozRozmycia();
  odswiezEdytor();
}

function wybierzRozmycie(i) {
  wybraneRozmycie = i;
  ulozRozmycia();
  odswiezListyPanelu();
  ulozPasyRozmyc();
}

function usunRozmycie(i) {
  rozmycia.splice(i, 1);
  wybraneRozmycie = -1;
  ulozRozmycia();
  odswiezEdytor();
}

// Prostokąt w granicach obrazu, najmniej 16 px
function poprawRozmycie(r) {
  const [w, h] = wymiaryKlipu();
  const szer = Math.min(Math.max(r.szer, 16), w);
  const wys = Math.min(Math.max(r.wys, 16), h);
  return { ...r, szer, wys, x: Math.min(Math.max(r.x, 0), w - szer), y: Math.min(Math.max(r.y, 0), h - wys) };
}

function ulozRozmycia() {
  const warstwa = $("rozmycia-warstwa");
  const p = prostokatObrazu();
  warstwa.hidden = !p || (!rozmycia.length && !rozmywanie);
  warstwa.classList.toggle("rysowanie", rozmywanie);
  warstwa.classList.toggle("nieaktywna", kadrowanie);
  if (warstwa.hidden) return warstwa.replaceChildren();
  Object.assign(warstwa.style, { left: `${p.x}px`, top: `${p.y}px`, width: `${p.szer}px`, height: `${p.wys}px` });
  const h = wymiaryKlipu()[1];
  const sila = silaRozmycia(h) * p.skala;
  // Elementy przebudowujemy tylko przy zmianie ich liczby (przeciąganie przesuwa istniejące)
  if (warstwa.childElementCount !== rozmycia.length * 2) {
    warstwa.replaceChildren();
    rozmycia.forEach((_, i) => {
      const efekt = document.createElement("div");
      efekt.className = "rozmycie";
      const ramka = document.createElement("div");
      ramka.className = "rozmycie-ramka";
      ramka.dataset.i = i;
      ramka.innerHTML =
        '<span class="rozmycie-uchwyt" data-u="nw"></span><span class="rozmycie-uchwyt" data-u="ne"></span>' +
        '<span class="rozmycie-uchwyt" data-u="sw"></span><span class="rozmycie-uchwyt" data-u="se"></span><span class="rozmycie-etykieta"></span>';
      ramka.addEventListener("pointerdown", (e) => ciagnijRozmycie(e, i));
      warstwa.append(efekt, ramka);
    });
  }
  rozmycia.forEach((r, i) => {
    const [efekt, ramka] = [warstwa.children[i * 2], warstwa.children[i * 2 + 1]];
    // Efekt leży dokładnie pod ramką: poza nią obraz zostaje ostry
    const polozenie = { left: `${r.x * p.skala}px`, top: `${r.y * p.skala}px`, width: `${r.szer * p.skala}px`, height: `${r.wys * p.skala}px` };
    Object.assign(efekt.style, polozenie);
    efekt.style.setProperty("--sila", `${sila.toFixed(1)}px`);
    Object.assign(ramka.style, polozenie);
    ramka.classList.toggle("wybrana", i === wybraneRozmycie);
    ramka.querySelector(".rozmycie-etykieta").textContent = `Rozmycie · ${calyKlip(r) ? "cały klip" : `${formatCzas(r.od)}–${formatCzas(r.koniec)}`}`;
  });
  odswiezWidocznoscRozmyc();
}

// Rozmycie widać tylko w swoich sekundach (wybrane — z ramką — zawsze, żeby dało się je przesuwać)
function odswiezWidocznoscRozmyc() {
  const warstwa = $("rozmycia-warstwa");
  if (warstwa.hidden || !rozmycia.length) return;
  const t = $("wideo").currentTime;
  rozmycia.forEach((r, i) => {
    const efekt = warstwa.children[i * 2];
    if (efekt) efekt.classList.toggle("poza-czasem", t < r.od || t > r.koniec);
  });
}

// Płynne włączanie i wyłączanie rozmycia w trakcie odtwarzania (timeupdate jest za rzadki)
function petlaRozmyc() {
  if ($("wideo").paused || !rozmycia.length) return;
  odswiezWidocznoscRozmyc();
  requestAnimationFrame(petlaRozmyc);
}
$("wideo").addEventListener("play", () => requestAnimationFrame(petlaRozmyc));

// Przesuwanie (środek) i zmiana rozmiaru (rogi) prostokąta
function ciagnijRozmycie(e, i) {
  if (e.button !== 0 || kadrowanie) return;
  e.preventDefault();
  e.stopPropagation();
  const p = prostokatObrazu();
  if (!p) return;
  if (wybraneRozmycie !== i) wybierzRozmycie(i);
  const u = e.target.dataset.u || "";
  const start = { ...rozmycia[i] };
  const [x0, y0] = [e.clientX, e.clientY];
  const el = e.currentTarget;
  el.setPointerCapture(e.pointerId);
  const ruch = (m) => {
    const dx = (m.clientX - x0) / p.skala, dy = (m.clientY - y0) / p.skala;
    const r = { ...start };
    if (!u) {
      r.x += dx;
      r.y += dy;
    } else {
      if (u.includes("w")) [r.x, r.szer] = [start.x + Math.min(dx, start.szer - 16), start.szer - Math.min(dx, start.szer - 16)];
      if (u.includes("e")) r.szer = start.szer + dx;
      if (u.includes("n")) [r.y, r.wys] = [start.y + Math.min(dy, start.wys - 16), start.wys - Math.min(dy, start.wys - 16)];
      if (u.includes("s")) r.wys = start.wys + dy;
      const [w, h] = wymiaryKlipu();
      if (r.x < 0) [r.szer, r.x] = [r.szer + r.x, 0];
      if (r.y < 0) [r.wys, r.y] = [r.wys + r.y, 0];
      r.szer = Math.min(r.szer, w - r.x);
      r.wys = Math.min(r.wys, h - r.y);
    }
    rozmycia[i] = poprawRozmycie(r);
    ulozRozmycia();
  };
  const koniec = () => {
    el.removeEventListener("pointermove", ruch);
    el.removeEventListener("pointerup", koniec);
    el.removeEventListener("pointercancel", koniec);
    odswiezEdytor();
  };
  el.addEventListener("pointermove", ruch);
  el.addEventListener("pointerup", koniec);
  el.addEventListener("pointercancel", koniec);
}

// Rysowanie nowego prostokąta (w trybie rozmywania)
$("rozmycia-warstwa").addEventListener("pointerdown", (e) => {
  if (e.button !== 0 || !rozmywanie || e.target.closest(".rozmycie-ramka")) return;
  e.preventDefault();
  const p = prostokatObrazu();
  if (!p) return;
  const warstwa = $("rozmycia-warstwa");
  const r0 = warstwa.getBoundingClientRect();
  const punkt = (m) => [(m.clientX - r0.left) / p.skala, (m.clientY - r0.top) / p.skala];
  const [ax, ay] = punkt(e);
  warstwa.setPointerCapture(e.pointerId);
  let i = -1;
  const ruch = (m) => {
    const [bx, by] = punkt(m);
    if (i < 0 && Math.hypot(bx - ax, by - ay) * p.skala < 6) return;
    const r = poprawRozmycie({ x: Math.min(ax, bx), y: Math.min(ay, by), szer: Math.abs(bx - ax), wys: Math.abs(by - ay), od: 0, koniec: dlugosc });
    if (i < 0) {
      rozmycia.push(r);
      i = rozmycia.length - 1;
      wybraneRozmycie = i;
    } else rozmycia[i] = r;
    ulozRozmycia();
  };
  const koniec = () => {
    warstwa.removeEventListener("pointermove", ruch);
    warstwa.removeEventListener("pointerup", koniec);
    warstwa.removeEventListener("pointercancel", koniec);
    if (i >= 0) odswiezEdytor();
  };
  warstwa.addEventListener("pointermove", ruch);
  warstwa.addEventListener("pointerup", koniec);
  warstwa.addEventListener("pointercancel", koniec);
});
// Kliknięcie w obraz poza prostokątami chowa ramkę wybranego
$("scena").addEventListener("pointerdown", (e) => {
  if (wybraneRozmycie >= 0 && !e.target.closest(".rozmycie-ramka")) wybierzRozmycie(-1);
});
// Prawy przycisk na rozmyciu (na obrazie albo na jego pasku pod osią czasu): menu z „Usuń”
function menuRozmycia(e, i) {
  if (!(i >= 0 && i < rozmycia.length)) return;
  e.preventDefault();
  e.stopPropagation();
  wybierzRozmycie(i);
  otworzMenu(e.clientX, e.clientY, [["kosz", "Usuń", () => usunRozmycie(i)]]);
}
$("rozmycia-warstwa").addEventListener("contextmenu", (e) => {
  const ramka = e.target.closest(".rozmycie-ramka");
  if (ramka) menuRozmycia(e, Number(ramka.dataset.i));
});
$("pasy-rozmyc").addEventListener("contextmenu", (e) => {
  const wiersz = e.target.closest(".pas-rozmycia");
  if (wiersz) menuRozmycia(e, [...$("pasy-rozmyc").children].indexOf(wiersz));
});
$("rozmyj").innerHTML = ikona("rozmycie");
$("rozmyj").addEventListener("click", () => przelaczRozmywanie());

// Paski rozmyć pod osią czasu: ta sama szerokość co oś; brzegi zmieniają sekundy, środek przesuwa całość
function ulozPasyRozmyc() {
  const kont = $("pasy-rozmyc");
  if (kont.children.length !== rozmycia.length) {
    kont.replaceChildren();
    rozmycia.forEach((_, i) => {
      const wiersz = document.createElement("div");
      wiersz.className = "pas-rozmycia";
      wiersz.innerHTML =
        `<div class="sciezka-opis"><span>Rozmycie ${i + 1}</span></div>` +
        '<div class="pas"><div class="pas-zakres"><span class="ucho lewe"></span><span class="pas-czas"></span><span class="ucho prawe"></span></div></div><div></div>';
      const pas = wiersz.querySelector(".pas");
      const [lewe, prawe] = wiersz.querySelectorAll(".ucho");
      lewe.addEventListener("pointerdown", (e) => ciagnijBrzeg(e, lewe, pas, rozmycia[i], "od", poZmianieCzasuRozmycia));
      prawe.addEventListener("pointerdown", (e) => ciagnijBrzeg(e, prawe, pas, rozmycia[i], "koniec", poZmianieCzasuRozmycia));
      wiersz.querySelector(".pas-zakres").addEventListener("pointerdown", (e) => przesunPasRozmycia(e, pas, i));
      kont.append(wiersz);
    });
  }
  rozmycia.forEach((r, i) => {
    const wiersz = kont.children[i];
    const z = wiersz.querySelector(".pas-zakres");
    z.style.left = `${procent(r.od)}%`;
    z.style.width = `${procent(r.koniec - r.od)}%`;
    wiersz.querySelector(".pas-czas").textContent = `${formatCzas(r.od)} – ${formatCzas(r.koniec)}`;
    wiersz.classList.toggle("wybrany", i === wybraneRozmycie);
  });
}

function poZmianieCzasuRozmycia() {
  ulozPasyRozmyc();
  ulozRozmycia();
  odswiezListyPanelu();
  zapamietajEdycjeZaChwile();
}

function przesunPasRozmycia(e, pas, i) {
  if (e.button !== 0 || e.target.closest(".ucho")) return;
  e.preventDefault();
  wybierzRozmycie(i);
  const el = e.currentTarget;
  el.setPointerCapture(e.pointerId);
  const r = pas.getBoundingClientRect();
  const start = { ...rozmycia[i] };
  const x0 = e.clientX;
  const ruch = (m) => {
    const dl = start.koniec - start.od;
    const od = Math.min(Math.max(start.od + ((m.clientX - x0) / r.width) * dlugosc, 0), dlugosc - dl);
    Object.assign(rozmycia[i], { od, koniec: od + dl });
    $("wideo").currentTime = od;
    poZmianieCzasuRozmycia();
  };
  const koniec = () => {
    el.removeEventListener("pointermove", ruch);
    el.removeEventListener("pointerup", koniec);
    odswiezEdytor();
  };
  el.addEventListener("pointermove", ruch);
  el.addEventListener("pointerup", koniec);
}

// ---------- Edytor: zapamiętane zmiany każdego klipu ----------
// Po wyjściu z edytora zmiany klipu (zaznaczenie, głośność ścieżek, kadr z proporcjami, format, rozmiar,
// „Zachowaj oryginał”) zostają zapamiętane i wracają, gdy otworzysz ten sam klip jeszcze raz.
// Pamięć okna (localStorage), klucz = ścieżka pliku. Rozmiar pliku pilnuje, że to dalej ten sam plik:
// po „Zastąp oryginał” albo podmianie pliku stare zmiany do niego nie pasują (i są zapominane).
// Część zmian da się przywrócić dopiero, gdy klip się wczyta (długość, ścieżki, wymiary obrazu) —
// do tego czasu czekają w „doPrzywrocenia”, a zapis bierze je stamtąd, a nie z pustego edytora.

function czytajPamiecEdycji() {
  try {
    const e = JSON.parse(localStorage.getItem(PAMIEC_EDYCJI));
    return e && typeof e === "object" ? e : {};
  } catch {
    return {};
  }
}

function piszPamiecEdycji(e) {
  const klucze = Object.keys(e);
  if (klucze.length > EDYCJE_MAX) {
    klucze.sort((a, b) => (e[a].czas || 0) - (e[b].czas || 0));
    for (const k of klucze.slice(0, klucze.length - EDYCJE_MAX)) delete e[k];
  }
  try {
    localStorage.setItem(PAMIEC_EDYCJI, JSON.stringify(e));
  } catch {}
}

function wczytajEdycje(klip) {
  edytowany = klip.sciezka;
  const zapis = czytajPamiecEdycji()[klip.sciezka];
  const pasuje = zapis && zapis.plik === klip.rozmiar;
  if (zapis && !pasuje) zapomnijEdycje(klip.sciezka, false);
  const { plik, czas, zakres: z, ...reszta } = pasuje ? zapis : {};
  doPrzywrocenia = reszta;
  zapamietaneZakres = Array.isArray(z) && z.length === 2 ? { start: Number(z[0]) || 0, koniec: Number(z[1]) || 0 } : null;
}

// Zaznaczenie po wczytaniu długości klipu: zapamiętane (w granicach klipu) albo cały klip
function zakresStartowy() {
  const z = zapamietaneZakres;
  if (!z || !dlugosc) return { start: 0, koniec: dlugosc };
  const start = Math.min(Math.max(z.start, 0), Math.max(dlugosc - 0.5, 0));
  const koniec = Math.min(Math.max(z.koniec, start + 0.5), dlugosc);
  return { start, koniec };
}

// Przywraca to, co już się da (wołane po każdym etapie wczytywania klipu)
function przywrocEdycje() {
  const p = doPrzywrocenia;
  if (!odtwarzany) return;
  if ("zachowaj" in p) {
    $("zachowaj").checked = !!p.zachowaj;
    delete p.zachowaj;
  }
  // Format i rozmiar dopiero z opisem pliku (WebP zależy od ffmpeg)
  if (("format" in p || "mb" in p) && infoKlipu !== INFO_DOMYSLNE) {
    if (["gif", "webp"].includes(p.format) && (p.format === "gif" || infoKlipu.webp)) formatZapisu = p.format;
    const mozliwe = formatZapisu === "mp4" ? ROZMIARY : [null, 10];
    if (mozliwe.includes(p.mb)) rozmiarDocelowy = p.mb;
    delete p.format;
    delete p.mb;
  }
  if ("glosnosci" in p && infoKlipu !== INFO_DOMYSLNE) {
    const g = Array.isArray(p.glosnosci) ? p.glosnosci : [];
    if (g.length === sciezkiGlosu.length) {
      sciezkiGlosu.forEach((s, i) => {
        s.glosnosc = Math.min(Math.max(Number(g[i]) || 0, 0), 2);
        if (s.glosnosc > 0) s.przed = s.glosnosc;
      });
      odswiezSciezki();
    }
    delete p.glosnosci;
  }
  if ("kadr" in p && wymiaryKlipu()[0]) {
    const k = p.kadr;
    if (k && [k.x, k.y, k.szer, k.wys].every(Number.isFinite)) {
      proporcjeKadru = Number(k.proporcje) || 0;
        kadr = poprawKadr({ x: k.x, y: k.y, szer: k.szer, wys: k.wys });
      kadrowanie = false;
      ulozKadr();
    }
    delete p.kadr;
  }
  // Ściszenia — gdy wiadomo, ile ścieżek ma klip; rozmycia — gdy znany jest rozmiar obrazu
  if ("wyciszenia" in p && infoKlipu !== INFO_DOMYSLNE && dlugosc) {
    const lista = Array.isArray(p.wyciszenia) ? p.wyciszenia : [];
    wyciszenia = lista
      .filter((w) => w && (w.sciezka === null || (Number.isInteger(w.sciezka) && w.sciezka < sciezkiGlosu.length)) && w.koniec > w.od)
      .map((w) => ({ sciezka: w.sciezka, od: Math.max(Number(w.od) || 0, 0), koniec: Math.min(Number(w.koniec) || 0, dlugosc), glosnosc: Math.min(Math.max(Number(w.glosnosc) || 0, 0), 1) }));
    delete p.wyciszenia;
  }
  if ("rozmycia" in p && wymiaryKlipu()[0] && dlugosc) {
    const lista = Array.isArray(p.rozmycia) ? p.rozmycia : [];
    rozmycia = lista
      .filter((r) => r && [r.x, r.y, r.szer, r.wys, r.od, r.koniec].every(Number.isFinite))
      .map((r) => poprawRozmycie({ x: r.x, y: r.y, szer: r.szer, wys: r.wys, od: Math.max(r.od, 0), koniec: Math.min(r.koniec, dlugosc) }));
    delete p.rozmycia;
    ulozRozmycia();
  }
}

// Zmiany otwartego klipu; null = nic nie zmieniono
function biezaceEdycje() {
  const e = {
    zakres: dlugosc ? (przyciete() ? [zakres.start, zakres.koniec] : null) : zapamietaneZakres && [zapamietaneZakres.start, zapamietaneZakres.koniec],
    glosnosci: glosnosciZmienione() ? glosnosci() : null,
    kadr: kadr && { x: kadr.x, y: kadr.y, szer: kadr.szer, wys: kadr.wys, proporcje: proporcjeKadru },
    format: animacja() ? formatZapisu : null,
    mb: rozmiarDocelowy,
    zachowaj: $("zachowaj").checked || null,
    wyciszenia: wyciszenia.length ? wyciszenia.map((w) => ({ ...w })) : null,
    rozmycia: rozmycia.length ? rozmycia.map((r) => ({ ...r })) : null,
    // To, co jeszcze czeka na wczytanie klipu, zostaje takie, jak było zapamiętane
    ...doPrzywrocenia,
  };
  for (const k of Object.keys(e)) if (e[k] === null || e[k] === undefined) delete e[k];
  return Object.keys(e).length ? e : null;
}

function zapamietajEdycje() {
  clearTimeout(zapisEdycji);
  zapisEdycji = null;
  if (!odtwarzany || edytowany !== odtwarzany.sciezka) return;
  const e = czytajPamiecEdycji();
  const zmiany = biezaceEdycje();
  if (zmiany) e[edytowany] = { ...zmiany, plik: odtwarzany.rozmiar, czas: Date.now() };
  else if (!(edytowany in e)) return;
  else delete e[edytowany];
  piszPamiecEdycji(e);
}

// Przy przeciąganiu uchwytów i linii głośności zapis idzie raz, po chwili spokoju
function zapamietajEdycjeZaChwile() {
  if (!edytowany) return;
  clearTimeout(zapisEdycji);
  zapisEdycji = setTimeout(zapamietajEdycje, 400);
  notujZaChwile();
}

// ---------- Edytor: Ctrl+Z / Ctrl+Y ----------
// Historia stanów edytora otwartego klipu. Stan trafia do niej po chwili spokoju (jedno przeciągnięcie
// uchwytu = jeden krok). Dopóki klip się wczytuje (czekają zapamiętane zmiany), stan jest tylko punktem
// startu, żeby Ctrl+Z nie cofał przywracania.
const HISTORIA_MAX = 100;
let historia = [];
let ponow = [];
let stanHistorii = null;
let notowanie = null;

function stanEdytora() {
  return JSON.stringify({
    zakres: [zakres.start, zakres.koniec],
    glosnosci: sciezkiGlosu.map((s) => s.glosnosc),
    kadr,
    proporcje: proporcjeKadru,
    wyciszenia,
    rozmycia,
    mb: rozmiarDocelowy,
    format: formatZapisu,
    zachowaj: $("zachowaj").checked,
  });
}

function wyczyscHistorie() {
  clearTimeout(notowanie);
  notowanie = null;
  historia = [];
  ponow = [];
  stanHistorii = null;
}

function notujStan() {
  clearTimeout(notowanie);
  notowanie = null;
  if (!odtwarzany || !dlugosc) return;
  const s = stanEdytora();
  if (s === stanHistorii) return;
  if (stanHistorii !== null && !Object.keys(doPrzywrocenia).length) {
    historia.push(stanHistorii);
    if (historia.length > HISTORIA_MAX) historia.shift();
    ponow = [];
  }
  stanHistorii = s;
}

function notujZaChwile() {
  clearTimeout(notowanie);
  notowanie = setTimeout(notujStan, 350);
}

function ustawStanEdytora(tekst) {
  const s = JSON.parse(tekst);
  zakres = { start: s.zakres[0], koniec: s.zakres[1] };
  sciezkiGlosu.forEach((sc, i) => {
    sc.glosnosc = s.glosnosci[i] ?? 1;
    if (sc.glosnosc > 0) sc.przed = sc.glosnosc;
  });
  kadr = s.kadr;
  proporcjeKadru = s.proporcje;
  kadrowanie = false;
  wyciszenia = s.wyciszenia;
  kreskaWyciszenia = null;
  rozmycia = s.rozmycia;
  rozmywanie = false;
  wybraneRozmycie = -1;
  rozmiarDocelowy = s.mb;
  formatZapisu = s.format;
  $("zachowaj").checked = s.zachowaj;
  zamknijOkienkoWyciszenia();
  odswiezSciezki();
  ulozKadr();
  ulozRozmycia();
  odswiezEdytor();
  clearTimeout(notowanie); // ustawiony stan to już punkt w historii
  notowanie = null;
}

function cofnijKrok(wstecz) {
  if (eksportTrwa) return;
  if (notowanie) notujStan(); // świeża zmiana, która jeszcze nie trafiła do historii
  const skad = wstecz ? historia : ponow;
  const dokad = wstecz ? ponow : historia;
  if (!skad.length || stanHistorii === null) return;
  dokad.push(stanHistorii);
  stanHistorii = skad.pop();
  ustawStanEdytora(stanHistorii);
}

// Znaczek „Niezapisane zmiany” na kafelkach biblioteki: klip ma zapamiętane zmiany z edytora
// (z długością zaznaczenia, gdy klip jest przycięty)
function odswiezZnaczkiZmian() {
  const pamiec = czytajPamiecEdycji();
  const rozmiary = new Map(kolejnosc.map((k) => [k.sciezka, k.rozmiar]));
  for (const karta of document.querySelectorAll("#siatka .karta.klip")) {
    const zn = karta.querySelector(".znaczek-zmian");
    if (!zn) continue;
    const zapis = pamiec[karta.dataset.sciezka];
    const jest = !!zapis && zapis.plik === rozmiary.get(karta.dataset.sciezka);
    zn.hidden = !jest;
    if (!jest) continue;
    const z = Array.isArray(zapis.zakres) ? zapis.zakres : null;
    const dl = z ? Math.max(Math.round(z[1] - z[0]), 1) : 0;
    zn.textContent = dl ? `Niezapisane zmiany · ${dl} s` : "Niezapisane zmiany";
    zn.title = "Niezapisane zmiany";
  }
}

// Klip zastąpiony nową wersją albo usunięty: jego zmiany już nie pasują
function zapomnijEdycje(sciezka, przestanZapisywac = true) {
  if (przestanZapisywac && edytowany === sciezka) {
    clearTimeout(zapisEdycji);
    zapisEdycji = null;
    edytowany = null;
  }
  const e = czytajPamiecEdycji();
  if (!(sciezka in e)) return;
  delete e[sciezka];
  piszPamiecEdycji(e);
}

// Zamknięcie Clipeona z otwartym edytorem też zapamiętuje zmiany
window.addEventListener("pagehide", zapamietajEdycje);
window.addEventListener("beforeunload", zapamietajEdycje);

// ---------- Edytor: przewijanie strzałkami i o klatkę ----------

function przewin(sekundy) {
  const v = $("wideo");
  if (!dlugosc) return;
  v.currentTime = Math.min(Math.max(v.currentTime + sekundy, zakres.start), Math.max(zakres.koniec - 0.05, zakres.start));
  odswiezGlowice();
}

function klatka(ile) {
  const v = $("wideo");
  if (!dlugosc) return;
  v.pause();
  const fps = infoKlipu.fps > 0 ? infoKlipu.fps : 60;
  // Numer bieżącej klatki, a cel w jej środku — zaokrąglenia nie zostawią obrazu na tej samej klatce
  const nr = Math.floor(v.currentTime * fps + 0.01) + ile;
  v.currentTime = Math.min(Math.max((nr + 0.5) / fps, 0), Math.max(dlugosc - 0.5 / fps, 0));
  odswiezGlowice();
}

// ---------- Edytor: znaczniki filmu ----------
// Znaczniki (skrót w trakcie filmu) są w pliku rozdziałami: kreski na osi czasu, kliknięcie skacze
// do znacznika, a [ i ] do poprzedniego / następnego.

function ulozZnaczniki() {
  const os = $("os");
  os.querySelectorAll(".os-znacznik").forEach((z) => z.remove());
  if (!dlugosc) return;
  (infoKlipu.znaczniki || []).forEach((t, i) => {
    if (t > dlugosc) return;
    const z = document.createElement("button");
    z.type = "button";
    z.className = "os-znacznik";
    z.style.left = `${procent(t)}%`;
    z.title = `Znacznik ${i + 1} (${formatCzas(t)})`;
    z.setAttribute("aria-label", z.title);
    // Bez przewijania osi pod spodem — skok dokładnie do znacznika
    z.addEventListener("pointerdown", (e) => e.stopPropagation());
    z.addEventListener("click", (e) => {
      e.stopPropagation();
      skoczDoZnacznika(t);
    });
    os.insertBefore(z, $("os-glowica"));
  });
}

function skoczDoZnacznika(t) {
  const v = $("wideo");
  v.currentTime = Math.min(Math.max(t, zakres.start), Math.max(zakres.koniec - 0.05, zakres.start));
  odswiezGlowice();
}

// Poprzedni (-1) albo następny (1) znacznik. Poprzedni liczymy z pół sekundy zapasu, żeby przy
// odtwarzaniu [ cofało do wcześniejszego, a nie do tego, który właśnie minął
function znacznikObok(kierunek) {
  const t = $("wideo").currentTime;
  const lista = infoKlipu.znaczniki || [];
  const cel = kierunek < 0 ? lista.findLast((z) => z < t - 0.5) : lista.find((z) => z > t + 0.05);
  if (cel === undefined) dymek(lista.length ? "Dalej nie ma znaczników" : "Ten film nie ma znaczników");
  else skoczDoZnacznika(cel);
}

// ---------- Edytor: format zapisu (MP4 / GIF / WebP) ----------

for (const b of $("formaty").children) {
  b.addEventListener("click", () => {
    if (b.disabled || eksportTrwa) return;
    formatZapisu = b.dataset.format;
    rozmiarDocelowy = null;
    przytnijDoAnimacji();
    odswiezEdytor();
  });
}

// GIF / WebP: dłuższe zaznaczenie przycinamy do 15 s od miejsca odtwarzania (krótsze zostaje, jak jest)
function przytnijDoAnimacji(cicho = false) {
  if (!animacja() || zakres.koniec - zakres.start <= ANIMACJA_MAX) return;
  const v = $("wideo");
  const start = Math.min(Math.max(v.currentTime, zakres.start), Math.max(zakres.koniec - ANIMACJA_MAX, 0));
  zakres = { start, koniec: Math.min(start + ANIMACJA_MAX, dlugosc) };
  v.currentTime = zakres.start;
  if (!cicho) dymek(`Zaznaczono ${ANIMACJA_MAX} s`);
}

// ---------- Edytor: kadrowanie ----------

// Wymiary obrazu klipu (z odtwarzacza, a gdy ten nie zna — z pliku)
function wymiaryKlipu() {
  const v = $("wideo");
  return [v.videoWidth || infoKlipu.szerokosc, v.videoHeight || infoKlipu.wysokosc];
}

// Gdzie na ekranie jest obraz w elemencie <video> (z czarnymi pasami po bokach albo u góry)
function prostokatObrazu() {
  const v = $("wideo");
  const [w, h] = wymiaryKlipu();
  const sz = v.clientWidth, wy = v.clientHeight;
  if (!w || !h || !sz || !wy) return null;
  const skala = Math.min(sz / w, wy / h);
  return { x: v.offsetLeft + (sz - w * skala) / 2, y: v.offsetTop + (wy - h * skala) / 2, szer: w * skala, wys: h * skala, skala };
}

function ulozKadr() {
  const warstwa = $("kadr-warstwa");
  const p = prostokatObrazu();
  warstwa.hidden = !(kadr && p);
  warstwa.classList.toggle("podglad", !kadrowanie);
  if (warstwa.hidden) return;
  Object.assign(warstwa.style, { left: `${p.x}px`, top: `${p.y}px`, width: `${p.szer}px`, height: `${p.wys}px` });
  Object.assign($("kadr").style, {
    left: `${kadr.x * p.skala}px`,
    top: `${kadr.y * p.skala}px`,
    width: `${kadr.szer * p.skala}px`,
    height: `${kadr.wys * p.skala}px`,
  });
  $("kadr-wymiary").textContent = `${Math.round(kadr.szer) & ~1} × ${Math.round(kadr.wys) & ~1}`;
}

// Kadr w granicach obrazu, nie mniejszy niż 32 px, z zachowaniem proporcji (gdy wybrane)
function poprawKadr(k, kotwica) {
  const [w, h] = wymiaryKlipu();
  const min = 32;
  let { x, y, szer, wys } = k;
  szer = Math.min(Math.max(szer, min), w);
  wys = Math.min(Math.max(wys, min), h);
  if (proporcjeKadru) {
    // Dopasowanie do proporcji: zmieniamy bok, którego nie ciągnięto
    if (kotwica === "pion") szer = wys * proporcjeKadru;
    else wys = szer / proporcjeKadru;
    if (szer > w) [szer, wys] = [w, w / proporcjeKadru];
    if (wys > h) [szer, wys] = [h * proporcjeKadru, h];
  }
  x = Math.min(Math.max(x, 0), w - szer);
  y = Math.min(Math.max(y, 0), h - wys);
  return { x, y, szer, wys };
}

function kadrNaSrodku() {
  const [w, h] = wymiaryKlipu();
  let szer = w * 0.8, wys = h * 0.8;
  if (proporcjeKadru) {
    wys = Math.min(h * 0.9, szer / proporcjeKadru);
    szer = wys * proporcjeKadru;
  }
  return poprawKadr({ x: (w - szer) / 2, y: (h - wys) / 2, szer, wys });
}

function przelaczKadrowanie() {
  // W pełnym ekranie kadrowanie jest schowane (ramka wraca po wyjściu z pełnego ekranu)
  if (wPelnym()) return;
  if (!wymiaryKlipu()[0]) return dymek("Kadrowanie niedostępne");
  kadrowanie = !kadrowanie;
  if (kadrowanie) ukryjWynik();
  if (kadrowanie && !kadr) kadr = kadrNaSrodku();
  if (kadrowanie) {
    $("wideo").pause();
    rozmywanie = false;
  }
  ulozKadr();
  ulozRozmycia();
  odswiezEdytor();
}
$("kadruj").innerHTML = ikona("kadr");
$("kadruj").addEventListener("click", przelaczKadrowanie);
$("kadr-usun").addEventListener("click", () => {
  kadr = null;
  kadrowanie = false;
  ulozKadr();
  ulozRozmycia();
  odswiezEdytor();
});
for (const b of $("proporcje").querySelectorAll("[data-proporcje]")) {
  b.addEventListener("click", () => {
    proporcjeKadru = Number(b.dataset.proporcje);
    // Wybór proporcji w panelu bez ramki = zacznij kadrować w tych proporcjach
    if (!kadr) return przelaczKadrowanie();
    if (!kadrowanie && !wPelnym()) {
      kadrowanie = true;
      $("wideo").pause();
    }
    if (kadr) {
      // Nowe proporcje wokół środka obecnego kadru
      const sx = kadr.x + kadr.szer / 2, sy = kadr.y + kadr.wys / 2;
      const k = poprawKadr({ ...kadr });
      kadr = poprawKadr({ ...k, x: sx - k.szer / 2, y: sy - k.wys / 2 });
    }
    ulozKadr();
    odswiezEdytor();
  });
}

// Przeciąganie ramki (środek = przesuwanie) i uchwytów (zmiana rozmiaru)
$("kadr").addEventListener("pointerdown", (e) => {
  if (!kadrowanie || e.button !== 0) return;
  e.preventDefault();
  e.stopPropagation();
  const p = prostokatObrazu();
  if (!p) return;
  const u = e.target.dataset.u || "";
  const start = { ...kadr };
  const [x0, y0] = [e.clientX, e.clientY];
  const el = $("kadr");
  el.setPointerCapture(e.pointerId);
  const ruch = (m) => {
    const dx = (m.clientX - x0) / p.skala, dy = (m.clientY - y0) / p.skala;
    let k = { ...start };
    if (!u) {
      k.x += dx;
      k.y += dy;
      kadr = poprawKadr(k);
    } else {
      if (u.includes("w")) [k.x, k.szer] = [start.x + Math.min(dx, start.szer - 32), start.szer - Math.min(dx, start.szer - 32)];
      if (u.includes("e")) k.szer = start.szer + dx;
      if (u.includes("n")) [k.y, k.wys] = [start.y + Math.min(dy, start.wys - 32), start.wys - Math.min(dy, start.wys - 32)];
      if (u.includes("s")) k.wys = start.wys + dy;
      // Ciągnięty bok nie może wyjść poza obraz
      const [w, h] = wymiaryKlipu();
      if (k.x < 0) [k.szer, k.x] = [k.szer + k.x, 0];
      if (k.y < 0) [k.wys, k.y] = [k.wys + k.y, 0];
      k.szer = Math.min(k.szer, w - k.x);
      k.wys = Math.min(k.wys, h - k.y);
      const pion = u === "n" || u === "s";
      k = poprawKadr(k, pion ? "pion" : "poziom");
      // Przy proporcjach ramka rośnie od przeciwległego rogu / boku
      if (proporcjeKadru) {
        if (u.includes("w")) k.x = start.x + start.szer - k.szer;
        if (u.includes("n")) k.y = start.y + start.wys - k.wys;
        k = poprawKadr(k, pion ? "pion" : "poziom");
      }
      kadr = k;
    }
    ulozKadr();
  };
  const koniec = () => {
    el.removeEventListener("pointermove", ruch);
    el.removeEventListener("pointerup", koniec);
    // Kadr na cały obraz = bez kadru
    const [w, h] = wymiaryKlipu();
    if (kadr && kadr.szer >= w - 1 && kadr.wys >= h - 1) kadr = { ...kadr, x: 0, y: 0, szer: w, wys: h };
    odswiezEdytor();
  };
  el.addEventListener("pointermove", ruch);
  el.addEventListener("pointerup", koniec);
});
new ResizeObserver(() => {
  ulozKadr();
  ulozRozmycia();
}).observe($("scena"));
document.addEventListener("fullscreenchange", () =>
  requestAnimationFrame(() => {
    ulozKadr();
    ulozRozmycia();
    ulozSciezki();
  }),
);

// ---------- Edytor: głośność słychać od razu ----------
// Osobne ścieżki (gra, Discord i reszta, mikrofon — albo jedyna ścieżka) grają osobno, każda przez własny „gain” (0–200%),
// a wideo jest wyciszone. Bez tego suwaki działałyby dopiero w zapisanym pliku.

async function przygotujDzwiekNaZywo(klip, info) {
  zatrzymajDzwiekNaZywo();
  const numery = opisySciezek(info).map((o) => o.nr);
  if (!numery.length) return;
  dzwiek.klip = klip;
  try {
    const dane = await Promise.all(numery.map((nr) => invoke("dzwiek_podgladu", { sciezka: klip.sciezka, nr })));
    if (odtwarzany !== klip || dzwiek.klip !== klip) return;
    dzwiek.ctx ||= new AudioContext();
    dzwiek.sciezki = dane.map((d) => {
      const adres = URL.createObjectURL(new Blob([d], { type: "audio/mp4" }));
      const a = new Audio(adres);
      a.preload = "auto";
      const zrodlo = dzwiek.ctx.createMediaElementSource(a);
      const g = dzwiek.ctx.createGain();
      zrodlo.connect(g).connect(dzwiek.ctx.destination);
      return { a, g, zrodlo, adres };
    });
    $("wideo").muted = true;
    ustawGlosnoscNaZywo(true);
    synchronizujDzwiek(true);
  } catch {
    // Bez podglądu na żywo zostaje dźwięk samego wideo (głośność słychać po zapisie)
    zatrzymajDzwiekNaZywo();
  }
}

function zatrzymajDzwiekNaZywo() {
  for (const s of dzwiek.sciezki) {
    s.a.pause();
    s.zrodlo.disconnect();
    s.a.removeAttribute("src");
    URL.revokeObjectURL(s.adres);
  }
  dzwiek.sciezki = [];
  dzwiek.klip = null;
  $("wideo").muted = false;
}

function ustawGlosnoscNaZywo(odRazu = false) {
  if (!dzwiek.sciezki.length || !dzwiek.ctx) return;
  const g = glosnosci();
  const v = $("wideo");
  dzwiek.sciezki.forEach((s, i) => {
    // Ścieżka ze ściszonymi fragmentami: głośność rozpisana z góry na oś czasu kontekstu dźwięku
    // (dokładnie na brzegach fragmentów); po przewinięciu, pauzie albo zmianie prędkości — od nowa
    const swoje = animacja() ? [] : wyciszenia.filter((w) => w.sciezka === null || w.sciezka === i);
    if (swoje.length || s.zaplanowane) {
      const teraz = dzwiek.ctx.currentTime;
      const t = v.currentTime;
      s.g.gain.cancelScheduledValues(teraz);
      s.g.gain.setValueAtTime(animacja() ? g[i] ?? 1 : wzmocnienie(i, t), teraz);
      s.zaplanowane = swoje.length > 0;
      if (!swoje.length || v.paused) return;
      const punkty = swoje.flatMap((w) => [w.od, w.od + 0.02, w.koniec - 0.02, w.koniec]).filter((p) => p > t).sort((a, b) => a - b);
      for (const p of punkty) s.g.gain.linearRampToValueAtTime(wzmocnienie(i, p), teraz + (p - t) / (v.playbackRate || 1));
      return;
    }
    const cel = g[i] ?? 1;
    // Krótkie wygładzenie zamiast skoku — bez trzasków przy przesuwaniu suwaka
    if (odRazu) s.g.gain.value = cel;
    else s.g.gain.setTargetAtTime(cel, dzwiek.ctx.currentTime, 0.015);
  });
}

function synchronizujDzwiek(wymus = false) {
  const v = $("wideo");
  for (const s of dzwiek.sciezki) {
    if (wymus || Math.abs(s.a.currentTime - v.currentTime) > 0.08) {
      try {
        s.a.currentTime = v.currentTime;
      } catch {}
    }
    s.a.playbackRate = v.playbackRate;
    if (v.paused || v.seeking) s.a.pause();
    else if (s.a.paused) {
      dzwiek.ctx.resume().catch(() => {});
      s.a.play().catch(() => {});
    }
  }
}

for (const zd of ["play", "playing", "pause", "seeked", "ratechange"]) {
  $("wideo").addEventListener(zd, () => {
    synchronizujDzwiek(zd !== "pause");
    if (wyciszenia.length) ustawGlosnoscNaZywo();
  });
}
$("wideo").addEventListener("seeking", () => dzwiek.sciezki.forEach((s) => s.a.pause()));
$("wideo").addEventListener("timeupdate", () => dzwiek.sciezki.length && synchronizujDzwiek());

// ---------- Edytor: licznik klatek podglądu (Ctrl+Shift+D) ----------
// Pokazuje, ile klatek na sekundę naprawdę wyświetla okno i ile gubi — do sprawdzania płynności podglądu.

let licznik = null;

function przelaczLicznik() {
  const el = $("licznik-klatek");
  const v = $("wideo");
  if (licznik) {
    clearInterval(licznik.zegar);
    licznik = null;
    el.hidden = true;
    return;
  }
  licznik = { klatki: 0, zegar: 0 };
  el.hidden = false;
  el.textContent = "Mierzę…";
  const nastepna = () => licznik && v.requestVideoFrameCallback?.(() => {
    if (!licznik) return;
    licznik.klatki++;
    nastepna();
  });
  nastepna();
  let poprzednia = performance.now();
  licznik.zegar = setInterval(() => {
    const teraz = performance.now();
    const fps = (licznik.klatki * 1000) / (teraz - poprzednia);
    licznik.klatki = 0;
    poprzednia = teraz;
    const q = v.getVideoPlaybackQuality?.() || {};
    el.textContent =
      `Podgląd: ${v.paused ? "pauza" : fps.toFixed(1) + " kl./s"}\n` +
      `Klip: ${infoKlipu.fps ? infoKlipu.fps + " kl./s" : "?"}, ${wymiaryKlipu().join("×")}\n` +
      `Zgubione: ${q.droppedVideoFrames ?? "?"} z ${q.totalVideoFrames ?? "?"}`;
    if (!v.requestVideoFrameCallback) el.textContent += "\n(brak requestVideoFrameCallback)";
  }, 1000);
}

// Ostatni wynik, żeby przeciąganie tej samej wersji nie zapisywało jej drugi raz
let ostatniEksport = null;

// Zapisuje wersję według zlecenia (z paskiem postępu); zwraca nowy klip albo rzuca błąd
async function eksportujTeraz(klip, zlecenie) {
  $("wideo").pause();
  zamknijOkienkoWyciszenia();
  eksportTrwa = true;
  $("postep").hidden = false;
  $("postep-pasek").style.width = "0%";
  if (!zlecenie.do_przeciagniecia) $("wynik").hidden = true;
  odswiezEdytor();
  $("eksport-info").textContent = zlecenie.do_przeciagniecia ? "Przygotowuję plik…" : "Zapisuję…";
  let blad = null;
  try {
    if (zlecenie.zastap) {
      // Odtwarzacz musi puścić plik, zanim zastąpimy go nową wersją
      zatrzymajDzwiekNaZywo();
      $("wideo").removeAttribute("src");
      $("wideo").load();
    }
    const { sciezka, rozmiar } = await invoke("eksportuj", { sciezka: klip.sciezka, zlecenie });
    // GIF i WebP nie trafiają do biblioteki — opis składamy z wyniku
    const lista = await invoke("klipy");
    return lista.find((k) => k.sciezka === sciezka) || { ...klip, sciezka, rozmiar, nazwa: sciezka.split("\\").pop() };
  } catch (e) {
    blad = String(e);
    throw e;
  } finally {
    eksportTrwa = false;
    $("postep").hidden = true;
    odswiezEdytor();
    if (blad) $("eksport-info").textContent = blad;
  }
}

$("eksportuj").addEventListener("click", async () => {
  if (!odtwarzany || eksportTrwa) return;
  const klip = odtwarzany;
  const zlecenie = biezaceZlecenie();
  zrobKadrWyniku();
  try {
    const nowy = await eksportujTeraz(klip, zlecenie);
    if (zlecenie.zastap) {
      // Zmiany są już w pliku — przy następnym otwarciu klip zaczyna od zera
      zapomnijEdycje(klip.sciezka);
      odtworz(nowy);
      dymek("Zapisano. Oryginał jest w Koszu");
    } else ostatniEksport = { klucz: klip.sciezka + JSON.stringify(zlecenie), sciezka: nowy.sciezka };
    pokazWynik(nowy);
    wczytajKlipy();
  } catch {}
});

// Co przeciągamy z podglądu: oryginał albo (przy zmianach) przyciętą wersję. Ta wersja powstaje
// w folderze tymczasowym (rdzeń sprząta go po dobie), a nie w bibliotece: przeciąganie na Discorda
// nie ma zapisywać klipu na dysk. Discord czyta plik dopiero przy wysyłaniu, więc plik musi chwilę poleżeć.
let ostatniePrzeciaganie = null;

async function plikDoPrzeciagniecia() {
  if (!odtwarzany) return null;
  if (!zmiany()) return odtwarzany.sciezka;
  if (eksportTrwa) throw "Poczekaj, aż skończy się zapisywanie";
  const klip = odtwarzany;
  const zlecenie = { ...biezaceZlecenie(), zastap: false };
  const klucz = klip.sciezka + JSON.stringify(zlecenie);
  // Ta sama wersja jest już zapisana w bibliotece albo gotowa do przeciągnięcia
  if (ostatniEksport && ostatniEksport.klucz === klucz) return ostatniEksport.sciezka;
  if (ostatniePrzeciaganie && ostatniePrzeciaganie.klucz === klucz) return ostatniePrzeciaganie.sciezka;
  dymek("Przygotowuję plik do przeciągnięcia…");
  const nowy = await eksportujTeraz(klip, { ...zlecenie, do_przeciagniecia: true });
  ostatniePrzeciaganie = { klucz, sciezka: nowy.sciezka };
  return nowy.sciezka;
}

// ---------- Po zapisie: mniejszy kadr zapisanego pliku w miejscu obrazu ----------

let wynikKlip = null;

/** Rysuje bieżącą klatkę tak, jak wyjdzie w pliku: z kadrem i rozmyciami (zanim zapis zwolni podgląd). */
function zrobKadrWyniku() {
  const v = $("wideo");
  const c = $("wynik-kadr");
  const ctx = c.getContext("2d");
  const [W, H] = [v.videoWidth, v.videoHeight];
  if (!W || !H || v.readyState < 2) {
    [c.width, c.height] = [16, 9];
    ctx.fillStyle = "#0b0b0b";
    return ctx.fillRect(0, 0, 16, 9);
  }
  const k = kadr ? { x: kadr.x, y: kadr.y, szer: kadr.szer, wys: kadr.wys } : { x: 0, y: 0, szer: W, wys: H };
  const skala = Math.min(1, 1280 / k.szer);
  c.width = Math.max(1, Math.round(k.szer * skala));
  c.height = Math.max(1, Math.round(k.wys * skala));
  const rysuj = () => ctx.drawImage(v, k.x, k.y, k.szer, k.wys, 0, 0, c.width, c.height);
  rysuj();
  const t = v.currentTime;
  for (const r of rozmycia) {
    if (t < r.od || t > r.koniec) continue;
    ctx.save();
    ctx.beginPath();
    ctx.rect((r.x - k.x) * skala, (r.y - k.y) * skala, r.szer * skala, r.wys * skala);
    ctx.clip();
    ctx.filter = `blur(${silaRozmycia(H) * skala}px)`;
    rysuj();
    ctx.restore();
  }
}

/** Rozmiar kadru: tyle, ile zostaje w scenie po nazwie i przyciskach, najwyżej 62% szerokości. */
function ulozWynik() {
  const el = $("wynik");
  if (el.hidden) return;
  const c = $("wynik-kadr");
  const scena = $("scena");
  const reszta = el.querySelector(".po-zapisie-gora").offsetHeight + el.querySelector(".wynik-akcje").offsetHeight;
  const maxW = Math.max(120, Math.min(scena.clientWidth * 0.62, scena.clientWidth - 36 - 112 - 4));
  const maxH = Math.max(60, scena.clientHeight - 36 - 38 - 36 - reszta - 4);
  const s = Math.min(maxW / c.width, maxH / c.height);
  c.style.width = `${Math.floor(c.width * s)}px`;
  c.style.height = `${Math.floor(c.height * s)}px`;
}
new ResizeObserver(ulozWynik).observe($("scena"));

function pokazWynik(klip) {
  wynikKlip = klip;
  $("wideo").pause();
  $("wynik-znak").innerHTML = zIkona("ptaszek", "Zapisano");
  $("wynik-nazwa").textContent = klip.nazwa;
  $("wynik-nazwa").title = klip.nazwa;
  $("wynik-opis").textContent = `${formatMB(klip.rozmiar)} · przeciągnij obraz do Discorda, Eksploratora lub przeglądarki`;
  // GIF / WebP nie odtworzy się w podglądzie klipu
  $("wynik-otworz").hidden = !/\.mp4$/i.test(klip.sciezka);
  $("wynik").hidden = false;
  ulozWynik();
}

function ukryjWynik() {
  $("wynik").hidden = true;
}

$("wynik-wroc").addEventListener("click", ukryjWynik);
// Zmiana w panelu, na osi czasu czy ścieżkach (i odtwarzanie, w przelaczGraj): wracamy do edycji
$("odtwarzacz").addEventListener(
  "pointerdown",
  (e) => {
    if ($("wynik").hidden || e.target.closest("#wynik, .pasek, .eksport, #menu")) return;
    ukryjWynik();
  },
  true,
);

przeciagalny($("wynik-przeciagnij"), () => wynikKlip && wynikKlip.sciezka);
$("wynik-folder").addEventListener("click", () => wynikKlip && pokazWFolderze(wynikKlip));
$("wynik-kopiuj").addEventListener("click", () => wynikKlip && kopiujKlip(wynikKlip));
$("wynik-otworz").addEventListener("click", () => wynikKlip && odtworz(wynikKlip));
przeciagalny($("wideo"), plikDoPrzeciagniecia);

$("odtw-zamknij").addEventListener("click", zamknijOdtwarzacz);
$("odtwarzacz").addEventListener("click", (e) => {
  if (e.target === $("odtwarzacz")) zamknijOdtwarzacz();
});
$("odtw-folder").addEventListener("click", () => odtwarzany && pokazWFolderze(odtwarzany));
$("odtw-kopiuj").addEventListener("click", () => odtwarzany && kopiujKlip(odtwarzany));
$("odtw-usun").addEventListener("click", () => odtwarzany && usun(odtwarzany));

// Klip do schowka jako plik — Ctrl+V w Discordzie, Eksploratorze albo przeglądarce wkleja go od razu
async function kopiujKlip(klip) {
  try {
    await invoke("kopiuj_klip", { sciezka: klip.sciezka });
    dymek("Skopiowano — wklej Ctrl+V w Discordzie");
  } catch (e) {
    dymek(String(e));
  }
}

async function pokazWFolderze(klip) {
  try {
    await invoke("pokaz_w_folderze", { sciezka: klip.sciezka });
  } catch (e) {
    dymek(String(e));
  }
}

async function usun(klip) {
  if (!(await confirm(`Przenieść klip „${klip.nazwa}” do Kosza?`))) return;
  if (odtwarzany && odtwarzany.sciezka === klip.sciezka) zamknijOdtwarzacz();
  try {
    await invoke("usun_klip", { sciezka: klip.sciezka });
    zapomnijEdycje(klip.sciezka);
    dymek("Klip przeniesiony do Kosza");
    wczytajKlipy();
  } catch (e) {
    dymek(String(e));
  }
}

// Szybka kompresja całego klipu z menu karty; postęp w dymku
async function kompresuj(klip, mb) {
  if (eksportTrwa) return dymek("Poczekaj, aż skończy się poprzedni zapis");
  eksportTrwa = true;
  const sluchacz = await listen("postep", (e) => dymek(`Kompresja do ${mb} MB… ${Math.round(e.payload * 100)}%`));
  dymek(`Kompresja do ${mb} MB…`);
  try {
    // koniec = 0 oznacza „do końca klipu” (długość ustala rdzeń)
    const zlecenie = { start: 0, koniec: 0, przyciete: false, dokladnie: false, rozmiar_mb: mb, zastap: false, glosnosci: [] };
    const { sciezka } = await invoke("eksportuj", { sciezka: klip.sciezka, zlecenie });
    sluchacz();
    dymek(`Gotowe: ${sciezka.split("\\").pop()}`);
    wczytajKlipy();
  } catch (e) {
    sluchacz();
    dymek(String(e));
  } finally {
    eksportTrwa = false;
  }
}

// Menu kontekstowe
let klipMenu = null;

function pokazMenu(x, y, klip) {
  klipMenu = klip;
  const pozycje = [["nozyczki", "Przytnij…", () => odtworz(klip)]];
  for (const mb of ROZMIARY.slice(1)) {
    if (mb * 1e6 < klip.rozmiar) pozycje.push(["kompresja", `Kompresuj do ${mb} MB`, () => kompresuj(klip, mb)]);
  }
  pozycje.push(
    ["gwiazdka", klip.ulubiony ? "Usuń z ulubionych" : "Dodaj do ulubionych", () => przelaczUlubiony(klip)],
    ["kopiuj", "Kopiuj (wklej Ctrl+V w Discordzie)", () => kopiujKlip(klip)],
    ["folder", "Pokaż w folderze", () => pokazWFolderze(klip)],
    ["olowek", "Zmień nazwę", () => zmienNazwe(klip)],
    ["kosz", "Usuń", () => usun(klip)],
  );
  otworzMenu(x, y, pozycje);
}

/** Menu pod prawym przyciskiem: pozycje to [ikona, tekst, akcja]. */
function otworzMenu(x, y, pozycje) {
  const m = $("menu");
  m.replaceChildren();
  const pozycja = (ikonaNazwa, tekst, akcja) => {
    const b = document.createElement("button");
    b.setAttribute("role", "menuitem");
    b.innerHTML = zIkona(ikonaNazwa, tekst);
    b.addEventListener("click", () => {
      ukryjMenu();
      akcja();
    });
    m.append(b);
  };
  for (const [ikonaNazwa, tekst, akcja] of pozycje) pozycja(ikonaNazwa, tekst, akcja);
  m.hidden = false;
  const { width, height } = m.getBoundingClientRect();
  m.style.left = `${Math.min(x, innerWidth - width - 8)}px`;
  m.style.top = `${Math.min(y, innerHeight - height - 8)}px`;
  m.querySelector("button").focus();
}

const ukryjMenu = () => ($("menu").hidden = true);

document.addEventListener("click", (e) => {
  if (!e.target.closest("#menu")) ukryjMenu();
});
document.addEventListener("keydown", (e) => {
  if (nasluchSkrotu) return;
  if (e.key === "Escape" && !$("menu").hidden) {
    ukryjMenu();
    return;
  }
  if (e.key === "Escape" && !$("okienko-wyciszenia").hidden) {
    zamknijOkienkoWyciszenia();
    return;
  }
  if (e.key === "Escape" && kreskaWyciszenia && !$("odtwarzacz").hidden) {
    usunKreskeWyciszenia();
    return;
  }
  if (e.key === "Escape" && !$("odtwarzacz").hidden && !wPelnym() && (rozmywanie || wybraneRozmycie >= 0)) {
    if (rozmywanie) przelaczRozmywanie(false);
    else wybierzRozmycie(-1);
    return;
  }
  if (e.key === "Escape") {
    ukryjMenu();
    // Pełny ekran zamyka się sam (Esc należy do przeglądarki) — nakładkę zostawiamy otwartą
    if (wPelnym()) return;
    if (!$("odtwarzacz").hidden) zamknijOdtwarzacz();
    else if (zaznaczone.size) wyczyscZaznaczenie();
  } else if (e.key === " " && !$("odtwarzacz").hidden && !e.target.closest("input, select, button, .uchwyt")) {
    e.preventDefault();
    przelaczGraj();
  } else if ((e.key === "f" || e.key === "F") && !$("odtwarzacz").hidden && !e.target.closest("input, select")) {
    e.preventDefault();
    przelaczPelnyEkran();
  } else if (!$("odtwarzacz").hidden && !e.target.closest("input, select, textarea, .uchwyt") && !e.ctrlKey && !e.altKey) {
    // ← / → o 5 s, , / . (czyli < / >) o jedną klatkę, C = kadrowanie, B = rozmycie, I / O = początek / koniec
    // fragmentu, [ / ] = poprzedni / następny znacznik, Delete = usuń wybrane rozmycie
    if (!$("okienko-wyciszenia").hidden) return;
    if (e.key === "ArrowLeft" || e.key === "ArrowRight") przewin(e.key === "ArrowLeft" ? -5 : 5);
    else if (e.key === "," || e.key === "<") klatka(-1);
    else if (e.key === "." || e.key === ">") klatka(1);
    else if (e.key === "c" || e.key === "C") przelaczKadrowanie();
    else if (e.key === "b" || e.key === "B") przelaczRozmywanie();
    else if (e.key === "i" || e.key === "I") przesun("start", $("wideo").currentTime);
    else if (e.key === "o" || e.key === "O") przesun("koniec", $("wideo").currentTime);
    else if ((e.key === "Delete" || e.key === "Backspace") && wybraneRozmycie >= 0) usunRozmycie(wybraneRozmycie);
    else if (e.key === "[" || e.key === "]") znacznikObok(e.key === "[" ? -1 : 1);
    else return;
    e.preventDefault();
    obudzSterowanie();
  } else if (
    !$("odtwarzacz").hidden && e.ctrlKey && !e.altKey && ["z", "Z", "y", "Y"].includes(e.key) &&
    !e.target.closest("input[type=text], input[type=search], textarea")
  ) {
    // Ctrl+Z = cofnij, Ctrl+Y albo Ctrl+Shift+Z = ponów
    e.preventDefault();
    cofnijKrok(e.key.toLowerCase() === "z" && !e.shiftKey);
  } else if (
    !$("odtwarzacz").hidden && e.ctrlKey && !e.shiftKey && (e.key === "c" || e.key === "C") &&
    !e.target.closest("input, textarea") && !getSelection().toString()
  ) {
    e.preventDefault();
    if (odtwarzany) kopiujKlip(odtwarzany);
  } else if (!$("odtwarzacz").hidden && e.ctrlKey && e.shiftKey && (e.key === "D" || e.key === "d")) {
    e.preventDefault();
    przelaczLicznik();
  }
});
// Bez domyślnego menu przeglądarki
document.addEventListener("contextmenu", (e) => e.preventDefault());

// ---------- Ustawienia ----------

// Gotowe ustawienia w kartach jakości. Pod nazwą widać liczby, żeby nie zgadywać, co ustawiają.
// Kontener ma w data-fps / data-bitrate pola, które przycisk wypełnia.
const PRESETY = {
  presety: [
    { nazwa: "Lekka", fps: 30, bitrate: 10 },
    { nazwa: "Standard", fps: 60, bitrate: 20, polecana: true },
    { nazwa: "Najwyższa", fps: 60, bitrate: 40 },
  ],
  "presety-pulpitu": [
    { nazwa: "Lekka", fps: 30, bitrate: 8 },
    { nazwa: "Standard", fps: 30, bitrate: 12, polecana: true },
    { nazwa: "Płynna", fps: 60, bitrate: 20 },
  ],
};

for (const [id, lista] of Object.entries(PRESETY)) {
  const kontener = $(id);
  for (const p of lista) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "segment";
    b.innerHTML = "<span></span><small></small>";
    b.querySelector("span").textContent = p.nazwa;
    b.querySelector("small").textContent = `${p.fps} kl./s · ${p.bitrate} Mb/s`;
    b.title = `${p.fps} klatek na sekundę, ${p.bitrate} Mb/s${p.polecana ? " (polecane)" : ""}`;
    b.addEventListener("click", () => {
      $(kontener.dataset.fps).value = p.fps;
      $(kontener.dataset.bitrate).value = p.bitrate;
      odswiezFormularz();
    });
    b.dataset.fps = p.fps;
    b.dataset.bitrate = p.bitrate;
    kontener.append(b);
  }
  // Wartości spoza presetów (wpisane w trybie „Dla nerdów”): zamiast żadnego podświetlenia widać „Własne”
  const wlasne = document.createElement("button");
  wlasne.type = "button";
  wlasne.className = "segment wlasne wybrany";
  wlasne.tabIndex = -1;
  wlasne.hidden = true;
  wlasne.innerHTML = "<span>Własne</span><small></small>";
  wlasne.title = "Własne ustawienia (Dla nerdów)";
  kontener.append(wlasne);
}

// Rozmiar filmów: przyciski zamiast listy. Lista #format-filmu zostaje polem formularza (ukrytym),
// a przyciski powstają z jej pozycji, bo mniejsze formaty zależą od karty graficznej.
const ROZMIARY_FILMU = { bez_zmian: ["Oryginał", "bez zmian"], hevc: ["Mniejszy", "HEVC · ok. ½"], av1: ["Najmniejszy", "AV1 · ok. ⅓"] };
function zbudujRozmiaryFilmu() {
  const lista = $("format-filmu");
  $("presety-filmu").replaceChildren(
    ...[...lista.options].filter((o) => ROZMIARY_FILMU[o.value]).map((o) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "segment";
      b.innerHTML = "<span></span><small></small>";
      b.querySelector("span").textContent = ROZMIARY_FILMU[o.value][0];
      b.querySelector("small").textContent = ROZMIARY_FILMU[o.value][1];
      b.title = o.textContent;
      b.dataset.format = o.value;
      b.addEventListener("click", () => {
        lista.value = o.value;
        lista.dispatchEvent(new Event("input", { bubbles: true }));
      });
      return b;
    }),
  );
}

// „Dla nerdów”: widok, nie ustawienie nagrywania — działa od razu i jest pamiętany w tym oknie
{
  const KLUCZ = "clipeon.dlaNerdow";
  const pokaz = (wl) => $("widok-ustawienia").classList.toggle("nerd", wl);
  let zapamietane = false;
  try { zapamietane = localStorage.getItem(KLUCZ) === "1"; } catch {}
  $("dla-nerdow").checked = zapamietane;
  pokaz(zapamietane);
  $("dla-nerdow").addEventListener("change", () => {
    pokaz($("dla-nerdow").checked);
    try { localStorage.setItem(KLUCZ, $("dla-nerdow").checked ? "1" : "0"); } catch {}
  });
}
for (const el of document.querySelectorAll("[data-ikona]")) el.innerHTML = ikona(el.dataset.ikona);

// Pola formularza i ich klucze w konfiguracji: [id pola, klucz, rodzaj].
// Rodzaj: "tak" = przełącznik, "liczba" = pole liczbowe, "tekst" = lista wyboru.
// Nowe ustawienie to jeden wiersz tutaj (i pole w index.html).
const POLA = [
  ["bufor", "bufor_sekundy", "liczba"],
  ["fps", "fps", "liczba"],
  ["bitrate", "bitrate_mbps", "liczba"],
  ["fps-pulpitu", "fps_pulpitu", "liczba"],
  ["bitrate-pulpitu", "bitrate_pulpitu_mbps", "liczba"],
  ["dzwiek", "dzwiek_systemowy", "tak"],
  ["dzwiek-osobno", "dzwiek_osobno", "tak"],
  ["mikrofon", "mikrofon", "tak"],
  ["dzwiek-zapisu", "dzwiek_zapisu", "tak"],
  ["powiadomienie-zapisu", "powiadomienie_zapisu", "tak"],
  ["ikona-zegar", "ikona_przy_zegarze", "tak"],
  ["aktualizacje", "sprawdzaj_aktualizacje", "tak"],
  ["animowane-tlo", "animowane_tlo", "tak"],
  ["kolorowy-napis", "kolorowy_napis", "tak"],
  ["format-filmu", "format_filmu", "tekst"],
  ["enkoder", "enkoder", "tekst"],
  ["metoda", "metoda_przechwytywania", "tekst"],
  ["monitor", "monitor", "tekst"],
  ["monitor-pulpitu", "monitor_pulpitu", "tekst"],
  ["mikrofon-urzadzenie", "mikrofon_urzadzenie", "tekst"],
  ["jezyk", "jezyk", "tekst"],
  ["tylko-gra", "tylko_gra", "tak"],
  ["glos", "glos", "tak"],
  ["glos-czulosc", "glos_czulosc", "liczba"],
  ["podpis-w-pliku", "podpis_w_pliku", "tak"],
];

function wpiszPola(c) {
  for (const [id, klucz, rodzaj] of POLA) {
    if (rodzaj === "tak") $(id).checked = c[klucz];
    else $(id).value = c[klucz];
    $(id).dispatchEvent(new Event("input")); // np. pary przycisków odświeżają się same
  }
}

function odczytajPola() {
  const c = {};
  for (const [id, klucz, rodzaj] of POLA) {
    c[klucz] = rodzaj === "tak" ? $(id).checked : rodzaj === "liczba" ? Number($(id).value) : $(id).value;
  }
  return c;
}

// Lista wyboru z zapisaną wartością. Zapisane urządzenie, którego teraz nie ma (odłączony monitor
// albo mikrofon), dostaje własną pozycję, żeby wybór nie zmienił się po cichu przy zapisie.
function wypelnijListe(select, opcje, zapisana, opisBraku) {
  select.replaceChildren(...opcje.map(([wartosc, opis]) => new Option(opis, wartosc)));
  select.value = zapisana;
  if (select.value !== zapisana && opisBraku) {
    select.append(new Option(opisBraku, zapisana));
    select.value = zapisana;
  }
}

let monitoryLista = []; // do podpowiedzi o odświeżaniu ekranu (Hz)

async function wczytajUstawienia() {
  const [u, monitory, mikrofony] = await Promise.all([invoke("ustawienia"), invoke("monitory"), invoke("mikrofony")]);
  cfg = u.cfg;
  zapisane = null; // wpisywanie pól poniżej to nie są zmiany użytkownika
  monitoryLista = monitory;
  ostatniWybor = `${stan.tryb}|${stan.monitor}`;

  // Listy wypełniamy przed wpisaniem wartości, żeby było z czego wybierać
  const domyslny = mikrofony.find((m) => m.domyslny);
  wypelnijListe(
    $("mikrofon-urzadzenie"),
    [["", domyslny ? `Domyślny systemowy (${domyslny.nazwa})` : "Domyślny systemowy"], ...mikrofony.map((m) => [m.id, m.nazwa])],
    cfg.mikrofon_urzadzenie,
    "Wybrany mikrofon (niepodłączony)",
  );
  const ekrany = [["", "Główny monitor"], ...monitory.map((m) => [m.id, m.opis + (m.hdr ? " · HDR" : "")])];
  wypelnijListe($("monitor"), ekrany, cfg.monitor, `${cfg.monitor} (niepodłączony)`);
  wypelnijListe($("monitor-pulpitu"), ekrany, cfg.monitor_pulpitu, `${cfg.monitor_pulpitu} (niepodłączony)`);
  $("monitor").dataset.hdr = JSON.stringify(monitory.filter((m) => m.hdr).map((m) => m.id));
  wypelnijListe($("enkoder"), u.enkodery, cfg.enkoder);
  wypelnijListe($("format-filmu"), u.formaty_filmu, cfg.format_filmu, "Wybrany format (ta karta go nie zapisuje)");
  zbudujRozmiaryFilmu();
  $("widok-ustawienia").classList.toggle("jeden-ekran", monitory.length < 2);
  wpiszPola(cfg);

  $("sprz-dni-wl").checked = cfg.sprzatanie_dni > 0;
  $("sprz-dni").value = cfg.sprzatanie_dni || 30;
  $("sprz-gb-wl").checked = cfg.sprzatanie_gb > 0;
  $("sprz-gb").value = cfg.sprzatanie_gb || 50;
  ustawSkrot($("skrot"), cfg.skrot);
  ustawSkrot($("skrot-filmu"), cfg.skrot_filmu);
  ustawSkrot($("skrot-znacznika"), cfg.skrot_znacznika ?? "Alt+F8");
  $("folder").textContent = cfg.folder_klipow;
  $("autostart").checked = u.autostart;
  $("wersja").textContent = u.wersja;
  glosNauczona = u.glos_nauczona;
  if (!naukaGlosu) pokazStanGlosu();
  zapisane = { ...zebraneUstawienia(), autostart: u.autostart };
  $("pasek-zapisu").classList.remove("blad", "zapisano");
  odswiezFormularz();
}

// Zależne części formularza: wyłączone pola, uwagi, szacunek RAM, podświetlony preset
function odswiezFormularz() {
  $("sprz-dni").disabled = !$("sprz-dni-wl").checked;
  $("sprz-gb").disabled = !$("sprz-gb-wl").checked;
  $("mikrofon-uwaga").textContent = $("mikrofon").checked ? "" : "Mikrofon wyłączony.";
  odswiezUwageGlosu();
  const uwagi = {
    hevc_amf: "Podgląd wymaga rozszerzenia HEVC. Discord w przeglądarce może nie odtworzyć.",
    av1_amf: "Radeon RX 7000: 2 czarne linie na dole.",
  };
  // Monitor z HDR: klip jest w zwykłych kolorach (SDR), więc może wyglądać inaczej niż gra
  const hdr = JSON.parse($("monitor").dataset.hdr || "[]");
  const zHdr = [$("monitor").value, $("monitor-pulpitu").value].some((v) => hdr.includes(v));
  $("monitor-uwaga").textContent = zHdr
    ? "HDR włączony. Klipy są w SDR."
    : "";
  // Film nagrywa się w jakości trybu, który jest teraz włączony
  const pulpit = stan.tryb === "pulpit";
  const [fpsFilmu, mbpsFilmu] = pulpit ? [$("fps-pulpitu").value, $("bitrate-pulpitu").value] : [$("fps").value, $("bitrate").value];
  $("jakosc-filmu").innerHTML = "Film ma jakość trybu, który akurat nagrywa. Teraz: <b></b>";
  $("jakosc-filmu").querySelector("b").textContent = `${pulpit ? "Pulpit" : "Gra"} · ${fpsFilmu} kl./s · ${mbpsFilmu} Mb/s`;
  // Ile mniej więcej zajmie godzina filmu w wybranym formacie (bitrate włączonego trybu + dźwięk)
  const naGodzine = (udzial) => formatMB(((Number(mbpsFilmu) || 0) * 1e6 * udzial + 480e3) / 8 * 3600);
  const film = {
    bez_zmian: `Godzina filmu zajmie ok. ${naGodzine(1)}.`,
    hevc: `Godzina: ok. ${naGodzine(0.45)} zamiast ${naGodzine(1)}. Podgląd wymaga rozszerzenia HEVC.`,
    av1: `Godzina: ok. ${naGodzine(0.33)} zamiast ${naGodzine(1)}. Starsze programy mogą nie otworzyć.`,
  };
  $("format-filmu-uwaga").textContent = film[$("format-filmu").value] || "";
  // Szacunek RAM bufora: obraz (bitrate) + dźwięk (160 kb/s na ścieżkę)
  const s = Number($("bufor").value);
  $("dzwiek-osobno").disabled = !$("dzwiek").checked;
  const sciezki = Number($("dzwiek").checked) * (1 + Number($("dzwiek-osobno").checked)) + Number($("mikrofon").checked);
  const ram = (mbps) => formatMB((s * ((Number(mbps) || 0) * 1e6 + sciezki * 160e3)) / 8);
  $("ram").textContent = `RAM: ok. ${ram($("bitrate").value)} (Gra), ${ram($("bitrate-pulpitu").value)} (Pulpit).`;
  // Więcej klatek niż odświeżanie ekranu nic nie da: ekran nie pokazuje nowych obrazów częściej
  const hzEkranu = (id) => (monitoryLista.find((m) => (id ? m.id === id : m.glowny)) || {}).hz || 0;
  for (const [pole, ekran, uwaga] of [["fps", "monitor", "hz-gry"], ["fps-pulpitu", "monitor-pulpitu", "hz-pulpitu"]]) {
    const hz = hzEkranu($(ekran).value);
    $(uwaga).textContent = hz && Number($(pole).value) > hz
      ? `Ekran ma ${hz} Hz, więc najwyżej ${hz} kl./s.`
      : "";
  }
  const wybrany = $("enkoder").value;
  $("enkoder-uwaga").textContent = uwagi[wybrany] || (wybrany.startsWith("hevc") ? uwagi.hevc_amf : "");
  $("bufor-wartosc").textContent = s >= 60 ? `${Math.floor(s / 60)} min${s % 60 ? ` ${s % 60} s` : ""}` : `${s} s`;
  for (const id of Object.keys(PRESETY)) {
    const k = $(id);
    const [fps, mbps] = [$(k.dataset.fps).value, $(k.dataset.bitrate).value];
    let pasuje = false;
    for (const b of k.querySelectorAll(".segment:not(.wlasne)")) {
      const ten = b.dataset.fps === fps && b.dataset.bitrate === mbps;
      b.classList.toggle("wybrany", ten);
      pasuje ||= ten;
    }
    const wlasne = k.querySelector(".wlasne");
    wlasne.hidden = pasuje;
    wlasne.querySelector("small").textContent = `${fps} kl./s · ${mbps} Mb/s`;
  }
  for (const b of $("presety-filmu").querySelectorAll(".segment")) b.classList.toggle("wybrany", b.dataset.format === $("format-filmu").value);
  odswiezPasekZapisu();
}

// ---------- Niezapisane zmiany: pasek zapisu i pytanie przy wychodzeniu ----------

let zapisane = null; // ustawienia z formularza zaraz po wczytaniu albo zapisie; null = formularz się wczytuje
let zapisujemy = false;

// Ustawienia tak, jak wyglądają w formularzu (to idzie do zapisu)
function zebraneUstawienia() {
  return {
    ...cfg,
    ...odczytajPola(),
    skrot: $("skrot").dataset.wartosc,
    skrot_filmu: $("skrot-filmu").dataset.wartosc,
    skrot_znacznika: $("skrot-znacznika").dataset.wartosc,
    folder_klipow: $("folder").textContent,
    sprzatanie_dni: $("sprz-dni-wl").checked ? Number($("sprz-dni").value) || 30 : 0,
    sprzatanie_gb: $("sprz-gb-wl").checked ? Number($("sprz-gb").value) || 50 : 0,
  };
}

// Klucz ustawienia → pole formularza (do zaznaczania zmienionych) i nazwa na liście w pytaniu
const POLE_KLUCZA = {
  ...Object.fromEntries(POLA.map(([id, klucz]) => [klucz, id])),
  skrot: "skrot", skrot_filmu: "skrot-filmu", skrot_znacznika: "skrot-znacznika", folder_klipow: "folder", sprzatanie_dni: "sprz-dni", sprzatanie_gb: "sprz-gb", autostart: "autostart",
};
const NAZWY_USTAWIEN = {
  bufor_sekundy: "Ile ostatnich sekund zapisywać", fps: "Gra: klatki/s", bitrate_mbps: "Gra: Mb/s",
  fps_pulpitu: "Pulpit: klatki/s", bitrate_pulpitu_mbps: "Pulpit: Mb/s", monitor: "Ekran gry", monitor_pulpitu: "Ekran pulpitu",
  format_filmu: "Rozmiar filmów", dzwiek_systemowy: "Dźwięk z gry i komputera", mikrofon: "Mój mikrofon",
  mikrofon_urzadzenie: "Który mikrofon", dzwiek_zapisu: "Dźwięk po zapisaniu", powiadomienie_zapisu: "Powiadomienie w rogu ekranu",
  ikona_przy_zegarze: "Ikona przy zegarze", sprawdzaj_aktualizacje: "Sprawdzanie nowej wersji", animowane_tlo: "Animowane tło",
  kolorowy_napis: "Napis z cząsteczek", enkoder: "Format wideo", metoda_przechwytywania: "Sposób przechwytywania obrazu",
  skrot: "Skrót do zapisania klipu", skrot_filmu: "Skrót do nagrywania filmu", skrot_znacznika: "Skrót znacznika w filmie",
  glos: "Zapisz klip głosem", glos_czulosc: "Czułość komendy głosowej", podpis_w_pliku: "Podpis Clipeona w pliku",
  jezyk: "Język", tylko_gra: "Nagrywaj tylko grę", folder_klipow: "Gdzie zapisywać klipy",
  sprzatanie_dni: "Usuwanie starych klipów", sprzatanie_gb: "Limit miejsca na klipy", autostart: "Uruchamianie razem z Windows",
};

// Które ustawienia różnią się od zapisanych
function zmienioneUstawienia() {
  if (!zapisane || !cfg) return [];
  const teraz = { ...zebraneUstawienia(), autostart: $("autostart").checked };
  return Object.keys(POLE_KLUCZA).filter((k) => JSON.stringify(teraz[k]) !== JSON.stringify(zapisane[k]));
}

// Są zmiany, których nie widać w nagrywaniu (ustawienia otwarte i niezapisane)
const niezapisane = () => !$("widok-ustawienia").hidden && zmienioneUstawienia().length > 0;

function odswiezPasekZapisu() {
  const klucze = zmienioneUstawienia();
  for (const el of document.querySelectorAll(".zmienione, .zmienione-pole")) el.classList.remove("zmienione", "zmienione-pole");
  for (const k of klucze) {
    const pole = $(POLE_KLUCZA[k]);
    const ust = pole && pole.closest(".ust");
    if (ust) ust.classList.add("zmienione");
    else pole?.closest("label")?.classList.add("zmienione-pole");
  }
  if (zapisujemy) return;
  const p = $("pasek-zapisu");
  if (klucze.length) {
    clearTimeout(odswiezPasekZapisu.t);
    p.classList.remove("zapisano");
    if (!p.classList.contains("blad")) {
      $("komunikat").textContent = klucze.length === 1
        ? `Niezapisana zmiana: ${NAZWY_USTAWIEN[klucze[0]]}`
        : `Niezapisane zmiany: ${klucze.length}`;
    }
    p.hidden = false;
  } else if (!p.classList.contains("zapisano")) {
    p.classList.remove("blad");
    p.hidden = true;
  }
}

// Pytanie przed zmianą, która zaczyna nagrywanie od nowa: "wroc", "zmien" albo "klip" (najpierw zapisz klip)
function pytajORestart() {
  const s = cfg?.bufor_sekundy || 30;
  const ile = s >= 60 ? `${Math.floor(s / 60)} min${s % 60 ? ` ${s % 60} s` : ""}` : `${s} s`;
  $("restart-opis").textContent = `Ostatnie ${ile} z bufora przepadnie.`;
  $("pytanie-restart").hidden = false;
  $("restart-klip").focus();
  return new Promise((gotowe) => {
    const koniec = (wynik) => {
      $("pytanie-restart").hidden = true;
      for (const [id, h] of przyciski) $(id).removeEventListener("click", h);
      document.removeEventListener("keydown", escape, true);
      gotowe(wynik);
    };
    const przyciski = [["restart-wroc", "wroc"], ["restart-zmien", "zmien"], ["restart-klip", "klip"]].map(([id, w]) => [id, () => koniec(w)]);
    const escape = (e) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      koniec("wroc");
    };
    for (const [id, h] of przyciski) $(id).addEventListener("click", h);
    document.addEventListener("keydown", escape, true);
  });
}

// Zapisuje formularz; zwraca true, gdy się udało (błąd zostaje na pasku zapisu)
async function zapiszUstawienia() {
  if (zapisujemy) return false;
  koniecNasluchu();
  const nowy = zebraneUstawienia();
  const autostart = $("autostart").checked;
  const p = $("pasek-zapisu");
  // Jakość, ekran albo dźwięk: nagrywanie zacznie się od nowa — pytamy, czy najpierw zapisać klip
  zapisujemy = true;
  const restart = await invoke("zmienia_nagrywanie", { cfg: nowy }).catch(() => true);
  if (restart && stan.nagrywa && !stan.pauza) {
    const wybor = await pytajORestart();
    if (wybor === "wroc") {
      zapisujemy = false;
      return false;
    }
    if (wybor === "klip") await invoke("zapisz_klip").catch((e) => dymek(String(e)));
  }
  $("zapisz-ustawienia").disabled = $("cofnij-zmiany").disabled = true;
  p.classList.remove("blad");
  $("komunikat").textContent = "Zapisuję…";
  try {
    await invoke("zapisz_ustawienia", { cfg: nowy, autostart });
    // Język od razu z formularza — to ta sama wartość, którą właśnie zapisał rdzeń
    window.Jezyk?.ustaw(nowy.jezyk);
    cfg = nowy;
    zapisane = { ...nowy, autostart };
    p.classList.add("zapisano");
    $("komunikat").textContent = restart ? "Zapisano, nagrywanie od nowa." : "Zapisano.";
    clearTimeout(odswiezPasekZapisu.t);
    odswiezPasekZapisu.t = setTimeout(() => {
      p.classList.remove("zapisano");
      odswiezPasekZapisu();
    }, 3500);
    odswiezPrzyciskZapisu();
    pokazStan(stan); // klatki na pasku stanu i podpowiedź przycisku filmu ze skrótem
    return true;
  } catch (e) {
    p.classList.add("blad");
    $("komunikat").textContent = String(e);
    return false;
  } finally {
    zapisujemy = false;
    $("zapisz-ustawienia").disabled = $("cofnij-zmiany").disabled = false;
    odswiezPasekZapisu();
  }
}

// Wyjście z ustawień (inna zakładka, ikona przy zegarze, zamknięcie okna). Przy niezapisanych zmianach
// pyta: Zapisz / Nie zapisuj / Wróć. Zwraca obietnicę: true = można wyjść.
let pytanie = null;

function moznaWyjsc() {
  if (!niezapisane()) return Promise.resolve(true);
  if (pytanie) return pytanie.obietnica;
  koniecNasluchu();
  const klucze = zmienioneUstawienia();
  const nazwy = klucze.slice(0, 6).map((k) => NAZWY_USTAWIEN[k]);
  if (klucze.length > 6) nazwy.push(`i ${klucze.length - 6} więcej`);
  $("pytanie-lista").replaceChildren(...nazwy.map((n) => Object.assign(document.createElement("li"), { textContent: n })));
  $("pytanie-zmiany").hidden = false;
  $("pytanie-zapisz").focus();
  pytanie = {};
  pytanie.obietnica = new Promise((gotowe) => (pytanie.gotowe = gotowe));
  return pytanie.obietnica;
}

function odpowiedz(wynik) {
  $("pytanie-zmiany").hidden = true;
  const p = pytanie;
  pytanie = null;
  p?.gotowe(wynik);
}

$("pytanie-wroc").addEventListener("click", () => odpowiedz(false));
$("pytanie-odrzuc").addEventListener("click", () => {
  odpowiedz(true);
  wczytajUstawienia(); // formularz wraca do zapisanych wartości
});
$("pytanie-zapisz").addEventListener("click", async () => {
  // Gdy zapis się nie uda, zostajemy w ustawieniach — błąd widać na pasku zapisu
  odpowiedz(await zapiszUstawienia());
});
$("pytanie-zmiany").addEventListener("click", (e) => e.target === $("pytanie-zmiany") && odpowiedz(false));
document.addEventListener("keydown", (e) => {
  if (pytanie && e.key === "Escape") {
    e.preventDefault();
    odpowiedz(false);
  }
});

// Każda zmiana w formularzu (zdarzenia wpisywania wędrują w górę do formularza)
$("formularz").addEventListener("input", () => {
  $("pasek-zapisu").classList.remove("blad");
  odswiezFormularz();
});

// Suwak „Ile ostatnich sekund”: przy przeciąganiu myszką zaczepia się na równych wartościach
// (30 s, 1 min, 1 min 30 s…), a pod suwakiem są kreski co minutę. Strzałki na klawiaturze chodzą co 5 s.
{
  const ZACZEP_CO = 30;
  const ZACZEP_ZASIEG = 7; // tyle sekund od równej wartości suwak jeszcze do niej „przyskakuje”
  const suwak = $("bufor");
  const [min, max] = [Number(suwak.min), Number(suwak.max)];
  let ciagnie = false;
  suwak.addEventListener("pointerdown", () => (ciagnie = true));
  for (const z of ["pointerup", "pointercancel", "blur"]) suwak.addEventListener(z, () => (ciagnie = false));
  // Ten nasłuch działa przed formularzem (zdarzenie najpierw trafia do suwaka), więc opis dostaje już równą wartość
  suwak.addEventListener("input", () => {
    if (!ciagnie) return;
    const s = Number(suwak.value);
    const rowna = Math.round(s / ZACZEP_CO) * ZACZEP_CO;
    if (rowna >= min && rowna <= max && Math.abs(s - rowna) <= ZACZEP_ZASIEG) suwak.value = rowna;
  });
  // Kreski: środek gałki (16 px) jedzie od 8 px do „szerokość − 8 px”
  for (let s = 60; s <= max; s += 60) {
    const kreska = document.createElement("i");
    kreska.style.left = `calc(8px + (100% - 16px) * ${(s - min) / (max - min)})`;
    if (s % 300 === 0) kreska.className = "duza";
    $("bufor-kreski").append(kreska);
  }
}

// Wybrany mikrofon ma być słychać, więc wybór urządzenia włącza „Mój mikrofon”
// Komenda głosowa: nauka frazy (3 powtórzenia) i uwagi pod przełącznikiem.
// Nauka nie zmienia ustawień — fraza zapisuje się od razu po trzecim powtórzeniu.
let glosNauczona = false;
let naukaGlosu = false;

function pokazStanGlosu(tekst) {
  $("glos-stan").textContent = tekst ?? (glosNauczona
    ? "Nauczona."
    : "Kliknij „Naucz frazy” i powiedz ją 3 razy.");
  $("glos-naucz").textContent = glosNauczona ? "Naucz od nowa" : "Naucz frazy";
  $("glos-usun").hidden = !glosNauczona;
  odswiezUwageGlosu();
}

function odswiezUwageGlosu() {
  const uwaga = !$("glos").checked ? ""
    : !$("mikrofon").checked ? "Wymaga „Mój mikrofon”."
    : !glosNauczona ? "Najpierw naucz frazy."
    : "";
  $("glos-uwaga").textContent = uwaga;
  $("glos-uwaga").hidden = !uwaga;
}

$("glos-naucz").addEventListener("click", async () => {
  if (naukaGlosu) return;
  naukaGlosu = true;
  $("glos-naucz").disabled = true;
  $("glos-usun").disabled = true;
  try {
    for (let i = 0; i < 3; i++) {
      pokazStanGlosu(`Powiedz teraz swoją frazę (${i + 1} z 3)…`);
      const w = await invoke("glos_probka", { odNowa: i === 0 });
      if (w.gotowe) glosNauczona = true;
    }
    pokazStanGlosu("Gotowe!");
    if (!$("glos").checked) {
      $("glos").checked = true;
      odswiezFormularz();
      $("glos-stan").textContent = "Gotowe! Zapisz zmiany.";
    }
  } catch (e) {
    pokazStanGlosu(String(e?.message || e));
  } finally {
    naukaGlosu = false;
    $("glos-naucz").disabled = false;
    $("glos-usun").disabled = false;
    $("glos-naucz").textContent = glosNauczona ? "Naucz od nowa" : "Naucz frazy";
  }
});

$("glos-usun").addEventListener("click", async () => {
  await invoke("glos_usun");
  glosNauczona = false;
  pokazStanGlosu();
});

$("glos").addEventListener("change", odswiezUwageGlosu);

$("mikrofon-urzadzenie").addEventListener("change", () => {
  $("mikrofon").checked = true;
  odswiezFormularz();
});

$("zmien-folder").addEventListener("click", async () => {
  const f = await invoke("wybierz_folder");
  if (f) $("folder").textContent = f;
  odswiezPasekZapisu();
});

// ---------- Ustawianie skrótu ----------
// Pola z data-skrot: kliknięcie zaczyna nasłuch, wciśnięta kombinacja go kończy. Na czas nasłuchu
// rdzeń wyłącza skróty Clipeona — inaczej wciśnięcie obecnego skrótu zapisałoby klip (albo zaczęło
// film) zamiast trafić do pola. Wciskane klawisze widać od razu na szaro („Ctrl + Alt + …”).

let nasluchSkrotu = null; // pole, które właśnie czeka na kombinację

function ustawSkrot(pole, wartosc) {
  pole.dataset.wartosc = wartosc;
  pole.textContent = wartosc || pole.dataset.pusty || "";
  pole.classList.toggle("pusty", !wartosc);
}

function zacznijNasluch(pole) {
  if (nasluchSkrotu === pole) return;
  if (nasluchSkrotu) koniecNasluchu();
  nasluchSkrotu = pole;
  uwagaSkrotu = false;
  pole.classList.add("nasluch");
  pole.textContent = "Naciśnij skrót…";
  invoke("wstrzymaj_skroty", { wstrzymaj: true });
}

// `wartosc`: nowy skrót, "" = bez skrótu, undefined = bez zmian (anulowanie)
function koniecNasluchu(wartosc) {
  const pole = nasluchSkrotu;
  if (!pole) return;
  nasluchSkrotu = null;
  pole.classList.remove("nasluch");
  ustawSkrot(pole, wartosc ?? pole.dataset.wartosc);
  invoke("wstrzymaj_skroty", { wstrzymaj: false });
  odswiezPasekZapisu();
}

for (const pole of document.querySelectorAll("[data-skrot]")) {
  pole.addEventListener("click", () => zacznijNasluch(pole));
  pole.addEventListener("blur", () => nasluchSkrotu === pole && koniecNasluchu());
}
// Okno straciło fokus (Alt+Tab, klik w grę): skróty muszą znów działać
window.addEventListener("blur", () => koniecNasluchu());

const modyfikatory = (e) => [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win"].filter(Boolean);

// Podgląd na szaro: to, co jest już wciśnięte, i wielokropek w miejscu brakującego klawisza.
// `uwaga` (np. „jest już zajęty”) zostaje do następnego wciśnięcia — puszczanie klawiszy jej nie zmazuje.
let uwagaSkrotu = false;

function pokazWciskane(e, uwaga) {
  const mod = modyfikatory(e);
  uwagaSkrotu = !!uwaga;
  nasluchSkrotu.textContent = uwaga || (mod.length ? `${mod.join(" + ")} + …` : "Naciśnij skrót…");
}

document.addEventListener("keydown", (e) => {
  if (!nasluchSkrotu) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.key === "Escape") return koniecNasluchu();
  // Delete / Backspace czyści skrót tam, gdzie wolno go nie mieć (film)
  if ((e.key === "Delete" || e.key === "Backspace") && nasluchSkrotu.dataset.pusty) return koniecNasluchu("");
  let klawisz = null;
  if (/^F([1-9]|1\d|2[0-4])$/.test(e.code)) klawisz = e.code;
  else if (/^Key[A-Z]$/.test(e.code)) klawisz = e.code.slice(3);
  else if (/^Digit\d$/.test(e.code)) klawisz = e.code.slice(5);
  if (!klawisz) return pokazWciskane(e); // sam modyfikator — czekamy na zwykły klawisz
  const mod = modyfikatory(e);
  // Litera lub cyfra bez modyfikatora zablokowałaby pisanie w całym systemie
  if (!mod.length && !klawisz.startsWith("F")) return pokazWciskane(e, `${klawisz} — dodaj Ctrl, Alt lub Shift…`);
  const skrot = [...mod, klawisz].join("+");
  // Ten sam skrót w obu polach: rdzeń i tak by go odrzucił, więc mówimy od razu
  const zajety = [...document.querySelectorAll("[data-skrot]")].some((p) => p !== nasluchSkrotu && p.dataset.wartosc === skrot);
  if (zajety) return pokazWciskane(e, `${skrot.replaceAll("+", " + ")} jest już zajęty…`);
  koniecNasluchu(skrot);
}, true);

document.addEventListener("keyup", (e) => {
  if (!nasluchSkrotu) return;
  e.preventDefault();
  if (!uwagaSkrotu) pokazWciskane(e);
}, true);

$("zapisz-ustawienia").addEventListener("click", zapiszUstawienia);
$("cofnij-zmiany").addEventListener("click", () => wczytajUstawienia());

function odswiezPrzyciskZapisu() {
  $("zapisz-klip").innerHTML = zIkona("zapisz", `Zapisz ${cfg ? cfg.bufor_sekundy : 30} s`);
  $("zapisz-klip").title = cfg ? `Skrót: ${cfg.skrot}` : "";
  window.Tlo?.wlacz(!cfg || cfg.animowane_tlo !== false);
  window.Napis?.wlacz(!cfg || cfg.kolorowy_napis !== false);
}

// ---------- Ikony i zakładka startowa ----------

$("odswiez").innerHTML = ikona("odswiez");
$("otworz-folder").innerHTML = zIkona("folder", "Folder");
for (const [id, ik, tytul] of [
  ["odtw-kopiuj", "kopiuj", "Kopiuj plik (Ctrl+C)"],
  ["odtw-folder", "folder", "Pokaż w folderze"],
  ["odtw-usun", "kosz", "Usuń"],
]) {
  $(id).innerHTML = ikona(ik);
  $(id).title = tytul;
  $(id).setAttribute("aria-label", tytul);
}
$("odtw-zamknij").innerHTML = zIkona("wstecz", "Klipy");
$("pusto-ikona").innerHTML = ikona("film");
$("wynik-ikona").innerHTML = ikona("przeciagnij");
$("wynik-otworz").innerHTML = zIkona("graj", "Otwórz");
$("wynik-kopiuj").innerHTML = zIkona("kopiuj", "Kopiuj");
$("wynik-folder").innerHTML = zIkona("folder", "Pokaż w folderze");
odswiezPrzyciskGraj();

// Zakładka startowa (wczytuje też ustawienia)
pokazZakladke(location.hash.slice(1));
invoke("ustawienia").then((u) => {
  cfg ??= u.cfg;
  // Język z ustawień (jezyk.js zaczął od zapamiętanego w oknie)
  window.Jezyk?.ustaw(u.cfg.jezyk);
  odswiezPrzyciskZapisu();
  pokazFilm(stan);
});

// ---------- Aktualizacje ----------

let instalujemy = false; // trwa pobieranie albo instalacja aktualizacji

function pokazAktualizacje(w) {
  if (instalujemy) return;
  const b = $("aktualizacja");
  b.hidden = !w;
  b.disabled = false;
  $("aktualizuj-teraz").hidden = !w;
  if (w) {
    b.innerHTML = zIkona("pobierz", `Aktualizuj do ${w.wersja}`);
    b.title = "Zainstaluj nową wersję";
    $("akt-wynik").textContent = `Dostępna wersja ${w.wersja}`;
  }
}

async function aktualizuj() {
  if (instalujemy) return;
  instalujemy = true;
  pokazPostep({ etap: "pobieranie", procent: 0 });
  try {
    await invoke("zainstaluj_aktualizacje");
  } catch (e) {
    instalujemy = false;
    dymek(String(e));
    pokazAktualizacje(await invoke("aktualizacja"));
  }
}

function pokazPostep(p) {
  if (p.etap === "blad") return; // komunikat pokazuje aktualizuj()
  const tekst =
    p.etap === "instalowanie"
      ? "Instalowanie… Clipeon uruchomi się ponownie"
      : `Pobieranie aktualizacji…${p.procent == null ? "" : ` ${p.procent}%`}`;
  for (const b of [$("aktualizacja"), $("aktualizuj-teraz")]) b.disabled = true;
  $("aktualizacja").hidden = false;
  $("aktualizacja").innerHTML = zIkona("pobierz", tekst);
  $("akt-wynik").textContent = tekst;
}

$("aktualizacja").addEventListener("click", aktualizuj);
$("aktualizuj-teraz").addEventListener("click", aktualizuj);
listen("aktualizacja-postep", (e) => {
  if (e.payload.etap !== "blad") {
    instalujemy = true; // instalację mogło też zacząć menu ikony przy zegarze
    pokazPostep(e.payload);
  } else {
    instalujemy = false;
    invoke("aktualizacja").then(pokazAktualizacje);
  }
});
$("autor").addEventListener("click", (e) => {
  e.preventDefault();
  invoke("otworz_repozytorium");
});
$("wesprzyj").addEventListener("click", (e) => {
  e.preventDefault();
  invoke("otworz_wsparcie");
});
$("sprawdz-teraz").addEventListener("click", async () => {
  const b = $("sprawdz-teraz");
  b.disabled = true;
  $("akt-wynik").textContent = "Sprawdzam…";
  try {
    const w = await invoke("sprawdz_aktualizacje");
    $("akt-wynik").textContent = w ? `Dostępna wersja ${w.wersja}` : "Masz najnowszą wersję.";
    pokazAktualizacje(w);
  } catch (e) {
    $("akt-wynik").textContent = String(e);
  } finally {
    b.disabled = false;
  }
});
invoke("aktualizacja").then(pokazAktualizacje);
listen("aktualizacja", (e) => pokazAktualizacje(e.payload));

listen("zakladka", (e) => pokazZakladke(e.payload));
// Zmiana języka: daty na liście klipów są pisane w języku okna — lista od nowa
document.addEventListener("zmiana-jezyka", () => {
  if (!$("widok-klipy").hidden) wczytajKlipy();
});
// Kliknięcie w dymek „Klip zapisany” (1.5.8): okno otwiera ten klip w edytorze. Klip czeka w Rust,
// bo okno mogło być zamknięte — wtedy zabieramy go przy starcie.
async function otworzKlipZDymka() {
  const sciezka = await invoke("klip_do_otwarcia").catch(() => null);
  if (!sciezka || odtwarzany?.sciezka === sciezka) return;
  const klip = (await invoke("klipy")).find((k) => k.sciezka === sciezka);
  if (klip) odtworz(klip);
}
listen("otworz-klip", otworzKlipZDymka);
otworzKlipZDymka();

listen("klip-zapisany", () => {
  dymek("Klip zapisany");
  odswiezKlipyGdyWidac();
});

// Okno schowane albo zakryte grą na pełnym ekranie: lista klipów (i miniatura nowego klipu) czeka,
// aż okno będzie widać — w czasie gry ffmpeg od miniatury nie zabiera procesora zapisowi klipu
let klipyDoOdswiezenia = false;
function odswiezKlipyGdyWidac() {
  if ($("widok-klipy").hidden) return;
  if (document.hidden) klipyDoOdswiezenia = true;
  else wczytajKlipy();
}
document.addEventListener("visibilitychange", () => {
  if (document.hidden || !klipyDoOdswiezenia) return;
  klipyDoOdswiezenia = false;
  if (!$("widok-klipy").hidden) wczytajKlipy();
});
