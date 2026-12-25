// Dymek u góry na środku monitora z grą: natywne okno warstwowe (UpdateLayeredWindow) rysowane
// w pamięci. Jeden niski rząd: po zapisie klipu kadr z niego, ptaszek, „Klip zapisany” i długość;
// pozostałe dymki (błędy, ostrzeżenia, aktualizacja) to znak stanu, tytuł i krótki opis. Czas do
// zniknięcia pokazuje tło w kolorze stanu, które kurczy się w lewo. Wygląd liczy rysunek_dymka.rs.
// Bez WebView — lekkie i niezawodne nad grą: zawsze na wierzchu, bez aktywacji (gra nie traci
// fokusu), przezroczyste dla myszy (poza dymkami z akcją po kliknięciu: „Klip zapisany” otwiera klip,
// alarm i aktualizacja — okno), pomijane przez menedżery okien kafelkowych (styl okna-narzędzia).
pub use crate::rysunek_dymka::{Kadr, Wybor, Znak, czas, rozmiar_kadru};
use crate::rysunek_dymka::{Prostokat, Tresc, Uklad, rysuj, sklej};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS,
    DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW,
    GetDC, GetTextExtentPoint32W, GetTextFaceW, HDC, HGDIOBJ, OUT_DEFAULT_PRECIS, ReleaseDC, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, MSG, PM_REMOVE, PeekMessageW,
    RegisterClassW, SW_SHOWNOACTIVATE, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, ShowWindow, TranslateMessage, ULW_ALPHA, UpdateLayeredWindow, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

/// Numer bieżącego dymka; starszy znika, gdy pojawi się nowszy.
static NUMER: AtomicU64 = AtomicU64::new(0);
/// Numer klikniętego dymka (0 = żaden) i miejsce kliknięcia (x << 32 | y, w pikselach okna dymka)
static KLIKNIETY: AtomicU64 = AtomicU64::new(0);
static MIEJSCE_KLIKU: AtomicU64 = AtomicU64::new(0);

/// Ostatnio zamówiony dymek. Dymek po zapisie czeka na kadr z klipu (ffmpeg), więc w tym czasie może
/// przyjść nowszy (kolejny zapis, błąd) — wtedy spóźniony nie wyskakuje już nad nim.
static ZAMOWIONY: AtomicU64 = AtomicU64::new(0);

/// Chowa bieżący dymek (np. alarm, gdy problem minął).
pub fn ukryj() {
    ZAMOWIONY.fetch_add(1, Ordering::SeqCst);
    NUMER.fetch_add(1, Ordering::SeqCst);
}

/// Rezerwuje miejsce w kolejce dymków; wywołać od razu przy zdarzeniu, zanim zacznie się coś długiego.
pub fn zamow() -> u64 {
    ZAMOWIONY.fetch_add(1, Ordering::SeqCst) + 1
}

/// Czy zamówiony dymek jest wciąż najnowszy (nic po nim nie zamówiono ani nie schowano)?
pub fn aktualny(zamowienie: u64) -> bool {
    ZAMOWIONY.load(Ordering::SeqCst) == zamowienie
}

/// Krój napisów: „Segoe UI Variable Text” z Windows 11, a gdzie go nie ma (Windows 10) — zwykłe
/// „Segoe UI”. Bez tego GDI podstawia jakiś inny krój i napisy wychodzą krzywe albo za szerokie.
fn kroj(dc: HDC) -> windows::core::PCWSTR {
    static WINDOWS_11: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let jest = *WINDOWS_11.get_or_init(|| unsafe {
        let f = CreateFontW(
            -12, 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0,
            w!("Segoe UI Variable Text"),
        );
        let stara = SelectObject(dc, HGDIOBJ(f.0));
        let mut nazwa = [0u16; 64];
        let n = GetTextFaceW(dc, Some(&mut nazwa)).max(0) as usize;
        SelectObject(dc, stara);
        let _ = DeleteObject(HGDIOBJ(f.0));
        String::from_utf16_lossy(&nazwa[..n.min(nazwa.len())]).trim_end_matches('\0').eq_ignore_ascii_case("Segoe UI Variable Text")
    });
    if jest { w!("Segoe UI Variable Text") } else { w!("Segoe UI") }
}

/// Lewa i prawa krawędź oraz góra monitora (piksele fizyczne) i skala DPI.
pub struct Miejsce {
    pub lewa: i32,
    pub prawa: i32,
    pub gora: i32,
    pub skala: f32,
}

unsafe extern "system" fn procedura(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Kliknięcie w dymek (tylko gdy dymek jest klikalny — inaczej mysz przechodzi do gry)
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP {
        // Współrzędne w oknie: dolne i górne 16 bitów (ze znakiem)
        let (x, y) = ((l.0 & 0xffff) as i16 as i32, ((l.0 >> 16) & 0xffff) as i16 as i32);
        MIEJSCE_KLIKU.store(((x as u32 as u64) << 32) | y as u32 as u64, Ordering::SeqCst);
        KLIKNIETY.store(NUMER.load(Ordering::SeqCst), Ordering::SeqCst);
        return LRESULT(0);
    }
    // Kliknięcie nie aktywuje okna (gra nie traci fokusu, dopóki użytkownik sam nie otworzy Clipeona)
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_MOUSEACTIVATE {
        return LRESULT(windows::Win32::UI::WindowsAndMessaging::MA_NOACTIVATE as isize);
    }
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

fn szeroki(t: &str) -> Vec<u16> {
    t.encode_utf16().collect()
}

/// Pokazuje dymek (blokuje bieżący wątek do jego zniknięcia — wywoływać z osobnego wątku).
/// `opis` stoi za kreską obok tytułu (przy klipie — długość); `trwale` = wisi, dopóki nie zastąpi go
/// inny dymek, `ukryj()` albo kliknięcie; `klik` = co zrobić po kliknięciu (wtedy dymek przyjmuje
/// kliknięcia zamiast przepuszczać je do gry); `kadr` = obrazek z zapisanego klipu po lewej stronie
/// (o rozmiarze `rozmiar_kadru(miejsce.skala)`).
pub fn pokaz(
    miejsce: Miejsce,
    tytul: &str,
    opis: &str,
    znak: Znak,
    trwale: bool,
    klik: Option<Box<dyn FnOnce() + Send>>,
    kadr: Option<Kadr>,
) {
    let klik = klik.map(|k| Box::new(move |_: Wybor| k()) as Box<dyn FnOnce(Wybor) + Send>);
    pokaz_wewn(miejsce, tytul, opis, znak, if trwale { f32::INFINITY } else { 2.0 }, klik, kadr, None);
}

/// Dymek z białym przyciskiem (np. „Aktualizuj”) i „×”: wisi `sekundy` albo do kliknięcia.
/// `klik` dostaje to, co kliknięto (przycisk, „×” albo resztę dymka); gdy dymek zniknie sam, nie jest wołany.
pub fn pokaz_z_przyciskiem(miejsce: Miejsce, tytul: &str, opis: &str, przycisk: &str, sekundy: f32, klik: Box<dyn FnOnce(Wybor) + Send>) {
    pokaz_wewn(miejsce, tytul, opis, Znak::Nowosc, sekundy, Some(klik), None, Some(przycisk));
}

#[allow(clippy::too_many_arguments)]
fn pokaz_wewn(
    miejsce: Miejsce,
    tytul: &str,
    opis: &str,
    znak: Znak,
    postoj: f32,
    klik: Option<Box<dyn FnOnce(Wybor) + Send>>,
    kadr: Option<Kadr>,
    przycisk: Option<&str>,
) {
    let numer = NUMER.fetch_add(1, Ordering::SeqCst) + 1;
    let s = miejsce.skala;
    let px = |v: f32| (v * s).round() as i32;

    unsafe {
        // Najpierw czcionki i szerokości napisów — od nich zależy szerokość dymka
        let ekran = GetDC(None);
        let dc = CreateCompatibleDC(Some(ekran));
        SetBkMode(dc, TRANSPARENT);
        let nazwa_kroju = kroj(dc);
        let czcionka = |rozmiar: f32, waga: i32| {
            CreateFontW(
                -px(rozmiar), 0, 0, 0, waga, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY, 0, nazwa_kroju,
            )
        };
        let (f_tytul, f_opis, f_przycisk) = (czcionka(14.0, 600), czcionka(13.0, 400), czcionka(12.5, 600));
        let szerokosc = |f: windows::Win32::Graphics::Gdi::HFONT, t: &str| {
            if t.is_empty() {
                return 0.0;
            }
            SelectObject(dc, HGDIOBJ(f.0));
            let mut rozmiar = SIZE::default();
            if GetTextExtentPoint32W(dc, &szeroki(t), &mut rozmiar).as_bool() { rozmiar.cx as f32 } else { 0.0 }
        };
        let monitor = (miejsce.prawa - miejsce.lewa) as f32;
        let tresc = Tresc {
            kadr: kadr.is_some(),
            tytul: szerokosc(f_tytul, tytul),
            opis: szerokosc(f_opis, opis),
            przycisk: przycisk.map(|p| szerokosc(f_przycisk, p)),
            najszerszy: (560.0 * s).min(monitor - 32.0 * s),
        };
        let uklad = Uklad::nowy(s, &tresc);
        let (szer, wys) = (uklad.szer, uklad.wys);
        let x = (miejsce.lewa + miejsce.prawa) / 2 - szer / 2;
        let y_cel = miejsce.gora + px(16.0);
        let usun_czcionki = || {
            let _ = DeleteObject(HGDIOBJ(f_tytul.0));
            let _ = DeleteObject(HGDIOBJ(f_opis.0));
            let _ = DeleteObject(HGDIOBJ(f_przycisk.0));
        };

        let instancja = GetModuleHandleW(None).unwrap_or_default();
        let klasa = w!("ClipeonPowiadomienie");
        let wc = WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: instancja.into(), lpszClassName: klasa, ..Default::default() };
        RegisterClassW(&wc); // druga rejestracja tej samej klasy po prostu się nie udaje — to w porządku
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE
                | if klik.is_some() { Default::default() } else { WS_EX_TRANSPARENT },
            klasa,
            w!("Clipeon"),
            WS_POPUP,
            x,
            y_cel,
            szer,
            wys,
            None,
            None,
            Some(instancja.into()),
            None,
        ) else {
            usun_czcionki();
            let _ = DeleteDC(dc);
            ReleaseDC(None, ekran);
            return crate::dziennik::blad("Nie udało się utworzyć dymka");
        };
        // Dymek nie trafia do nagrania (tryb pulpitu, ddagrab i Windows.Graphics.Capture go pomijają);
        // Windows 10 starszy niż 2004 nie zna tej flagi — wtedy dymek po prostu bywa widoczny w klipie
        let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);

        // Obraz dymka w pamięci (32 bit, od góry)
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: szer,
                biHeight: -wys,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bity: *mut std::ffi::c_void = std::ptr::null_mut();
        let Ok(bitmapa) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bity, None, 0) else {
            usun_czcionki();
            let _ = DeleteDC(dc);
            ReleaseDC(None, ekran);
            let _ = DestroyWindow(hwnd);
            return;
        };
        let stara = SelectObject(dc, HGDIOBJ(bitmapa.0));
        let piksele = std::slice::from_raw_parts_mut(bity as *mut u32, (szer * wys) as usize);

        // Tekst (GDI, wygładzanie w odcieniach szarości — ClearType nie pasuje do przezroczystości)
        let tekst = |f: windows::Win32::Graphics::Gdi::HFONT, kolor: u32, tekst: &str, gdzie: Prostokat, wyrownanie| {
            SelectObject(dc, HGDIOBJ(f.0));
            SetTextColor(dc, COLORREF(kolor));
            let mut t = szeroki(tekst);
            let mut r = RECT {
                left: gdzie.x as i32,
                top: gdzie.y as i32,
                right: (gdzie.x + gdzie.w).ceil() as i32,
                bottom: (gdzie.y + gdzie.h) as i32,
            };
            DrawTextW(dc, &mut t, &mut r, wyrownanie | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX);
        };
        // Klatka dymka z tłem czasu albo bez: rysunek, napisy, potem alfa z kształtu i kolory mnożone
        // przez nią (premultiplied) — GDI zeruje kanał alfa tam, gdzie pisze
        let mut klatka = |tlo_czasu: bool| {
            let pokrycie = rysuj(piksele, &uklad, znak, kadr.as_ref(), tlo_czasu);
            tekst(f_tytul, 0x00F3_F3F3, tytul, uklad.tytul, DT_LEFT);
            if let Some(o) = uklad.opis {
                tekst(f_opis, 0x0093_8E8E, opis, o, DT_LEFT);
            }
            if let (Some(napis), Some(p)) = (przycisk, uklad.przycisk) {
                tekst(f_przycisk, 0x0011_1111, napis, p, DT_CENTER);
            }
            for (p, c) in piksele.iter_mut().zip(&pokrycie) {
                let a = (c * 255.0) as u32;
                let skaluj = |v: u32| v * a / 255;
                let (r, g, b) = ((*p >> 16) & 0xff, (*p >> 8) & 0xff, *p & 0xff);
                *p = (a << 24) | (skaluj(r) << 16) | (skaluj(g) << 8) | skaluj(b);
            }
            piksele.to_vec()
        };
        // Dymek z przyciskiem wisi długo i ma swój „×” — bez tła czasu; trwały ma tło na całej szerokości
        let z_tlem = przycisk.is_none();
        let bez_tla = klatka(false);
        let tlo = if z_tlem { klatka(true) } else { bez_tla.clone() };

        // Animacja: zjazd z góry z pojawieniem się, ~2 s postoju, płynne zniknięcie w górę
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let start = Instant::now();
        let (wejscie, wyjscie) = (0.22f32, 0.3f32);
        let mut postoj = postoj;
        let mut klik = klik;
        loop {
            let mut t = start.elapsed().as_secs_f32();
            // Nowszy dymek zastępuje ten od razu
            if NUMER.load(Ordering::SeqCst) != numer {
                break;
            }
            // Kliknięcie: akcja i płynne zniknięcie
            if KLIKNIETY.load(Ordering::SeqCst) == numer {
                KLIKNIETY.store(0, Ordering::SeqCst);
                let gdzie = MIEJSCE_KLIKU.load(Ordering::SeqCst);
                let wybor = uklad.trafienie((gdzie >> 32) as i32 as f32, gdzie as u32 as i32 as f32);
                if let Some(k) = klik.take() {
                    k(wybor);
                }
                postoj = (t - wejscie).max(0.0);
                t = start.elapsed().as_secs_f32();
            }
            // Kursor nad klikalnym dymkiem wstrzymuje odliczanie (zdąży się w niego kliknąć)
            if klik.is_some() && postoj.is_finite() && t >= wejscie && t < wejscie + postoj {
                let mut k = POINT::default();
                if GetCursorPos(&mut k).is_ok() && k.x >= x && k.x < x + szer && k.y >= y_cel && k.y < y_cel + wys {
                    postoj = postoj.max(t - wejscie + 0.6);
                }
            }
            if t > wejscie + postoj + wyjscie {
                break;
            }
            let (alfa, przesuniecie) = if t < wejscie {
                let k = 1.0 - (1.0 - t / wejscie).powi(3);
                (k, (1.0 - k) * -14.0)
            } else if t < wejscie + postoj {
                (1.0, 0.0)
            } else {
                let k = (t - wejscie - postoj) / wyjscie;
                (1.0 - k, k * k * -10.0)
            };
            // Ile czasu zostało: tło w kolorze stanu kurczy się w lewo (trwały dymek ma je całe)
            if z_tlem {
                let zostalo = if postoj.is_finite() { 1.0 - ((t - wejscie) / postoj.max(0.01)).clamp(0.0, 1.0) } else { 1.0 };
                sklej(piksele, &bez_tla, &tlo, &uklad, znak, zostalo);
            }
            let poz = POINT { x, y: y_cel + px(przesuniecie) };
            let rozmiar = SIZE { cx: szer, cy: wys };
            let zrodlo = POINT { x: 0, y: 0 };
            let mieszanie = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: (alfa.clamp(0.0, 1.0) * 255.0) as u8,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                hwnd, Some(ekran), Some(&poz), Some(&rozmiar), Some(dc), Some(&zrodlo), COLORREF(0), Some(&mieszanie), ULW_ALPHA,
            );
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(Duration::from_millis(15));
        }

        let _ = DestroyWindow(hwnd);
        SelectObject(dc, stara);
        let _ = DeleteObject(HGDIOBJ(bitmapa.0));
        usun_czcionki();
        let _ = DeleteDC(dc);
        ReleaseDC(None, ekran);
    }
}
