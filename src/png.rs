// Najprostszy zapis PNG (bez kompresji): ikony programów w bibliotece klipów mają 48×48 px,
// więc nieskompresowany plik to ~9 KB — nie warto dokładać do programu całej biblioteki obrazków.

/// PNG z pikseli RGBA (wiersz po wierszu, od góry).
pub fn zakoduj(rgba: &[u8], szer: u32, wys: u32) -> Vec<u8> {
    assert_eq!(rgba.len(), (szer * wys * 4) as usize, "zły rozmiar obrazka");
    // Każdy wiersz zaczyna się bajtem filtra (0 = bez filtra)
    let wiersz = szer as usize * 4;
    let mut surowe = Vec::with_capacity((wiersz + 1) * wys as usize);
    for w in rgba.chunks(wiersz) {
        surowe.push(0);
        surowe.extend_from_slice(w);
    }

    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut naglowek = Vec::with_capacity(13);
    naglowek.extend_from_slice(&szer.to_be_bytes());
    naglowek.extend_from_slice(&wys.to_be_bytes());
    // 8 bitów na kanał, RGBA, kompresja/filtr/przeplot standardowe
    naglowek.extend_from_slice(&[8, 6, 0, 0, 0]);
    kawalek(&mut png, b"IHDR", &naglowek);
    kawalek(&mut png, b"IDAT", &zlib_bez_kompresji(&surowe));
    kawalek(&mut png, b"IEND", &[]);
    png
}

fn kawalek(png: &mut Vec<u8>, rodzaj: &[u8; 4], dane: &[u8]) {
    png.extend_from_slice(&(dane.len() as u32).to_be_bytes());
    let poczatek = png.len();
    png.extend_from_slice(rodzaj);
    png.extend_from_slice(dane);
    let suma = crc32(&png[poczatek..]);
    png.extend_from_slice(&suma.to_be_bytes());
}

/// Strumień zlib z blokami „stored” (deflate bez kompresji, po 65 535 bajtów).
fn zlib_bez_kompresji(dane: &[u8]) -> Vec<u8> {
    let mut wyjscie = vec![0x78, 0x01];
    let bloki: Vec<&[u8]> = if dane.is_empty() { vec![&[]] } else { dane.chunks(65_535).collect() };
    for (i, blok) in bloki.iter().enumerate() {
        wyjscie.push(u8::from(i + 1 == bloki.len()));
        let n = blok.len() as u16;
        wyjscie.extend_from_slice(&n.to_le_bytes());
        wyjscie.extend_from_slice(&(!n).to_le_bytes());
        wyjscie.extend_from_slice(blok);
    }
    wyjscie.extend_from_slice(&adler32(dane).to_be_bytes());
    wyjscie
}

fn crc32(dane: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in dane {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn adler32(dane: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in dane {
        a = (a + x as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn sumy_kontrolne_zgadzaja_sie_ze_wzorem() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn png_ma_naglowek_i_wszystkie_piksele() {
        let (szer, wys) = (48, 48);
        let rgba: Vec<u8> = (0..szer * wys * 4).map(|i| (i % 251) as u8).collect();
        let png = zakoduj(&rgba, szer, wys);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");
        // Nagłówek + IHDR + IDAT (zlib: 2 + 5 na blok + dane + 4) + IEND
        let surowe = (szer * 4 + 1) * wys;
        assert_eq!(png.len() as u32, 8 + 25 + 12 + 2 + 5 + surowe + 4 + 12);
    }
}
