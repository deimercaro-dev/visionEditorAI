//! Lee de un MP4 o MOV solo lo justo: cuadros por segundo, duración y tamaño.

use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

use crate::Medidas;

/// Un índice mayor que esto no es de un video normal.
const INDICE_MAXIMO: u64 = 64 * 1024 * 1024;

/// `None` si no es MP4 o no trae los datos; el video se puede revisar igual.
pub fn medir(ruta: &Path) -> Option<Medidas> {
    let mut archivo = File::open(ruta).ok()?;
    let fin = archivo.metadata().ok()?.len();
    let mut pos = 0;
    while pos + 8 <= fin {
        archivo.seek(SeekFrom::Start(pos)).ok()?;
        let mut cabeza = [0; 16];
        archivo.read_exact(&mut cabeza[..8]).ok()?;
        let corto = u64::from(u32::from_be_bytes(cabeza[..4].try_into().ok()?));
        let (largo, inicio) = match corto {
            0 => (fin - pos, 8),
            1 => {
                archivo.read_exact(&mut cabeza[8..]).ok()?;
                (u64::from_be_bytes(cabeza[8..].try_into().ok()?), 16)
            }
            n => (n, 8),
        };
        if largo < inicio {
            return None;
        }
        if &cabeza[4..8] == b"moov" {
            let n = largo - inicio;
            if n > INDICE_MAXIMO || pos + largo > fin {
                return None;
            }
            let mut datos = vec![0; usize::try_from(n).ok()?];
            archivo.read_exact(&mut datos).ok()?;
            return cajas(&datos).filter(|(t, _)| t == b"trak").find_map(|(_, d)| pista(d));
        }
        pos = pos.checked_add(largo)?;
    }
    None
}

/// Recorre las cajas de un trozo. Se detiene en la primera que no cuadre.
fn cajas(mut datos: &[u8]) -> impl Iterator<Item = (&[u8; 4], &[u8])> {
    std::iter::from_fn(move || {
        let largo = u32_en(datos, 0)? as usize;
        let tipo: &[u8; 4] = datos.get(4..8)?.try_into().ok()?;
        let cuerpo = datos.get(8..largo)?;
        datos = &datos[largo..];
        Some((tipo, cuerpo))
    })
}

fn caja<'a>(datos: &'a [u8], tipo: &[u8; 4]) -> Option<&'a [u8]> {
    cajas(datos).find(|(t, _)| *t == tipo).map(|(_, d)| d)
}

fn u32_en(datos: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_be_bytes(datos.get(pos..pos + 4)?.try_into().ok()?))
}

fn pista(trak: &[u8]) -> Option<Medidas> {
    let mdia = caja(trak, b"mdia")?;
    if caja(mdia, b"hdlr")?.get(8..12)? != b"vide" {
        return None;
    }
    let mdhd = caja(mdia, b"mdhd")?;
    let escala = u32_en(mdhd, if mdhd.first()? == &1 { 20 } else { 12 })?;
    let stts = caja(caja(caja(mdia, b"minf")?, b"stbl")?, b"stts")?;
    let (mut cuadros, mut tiempo) = (0_u64, 0_u64);
    for i in 0..u32_en(stts, 4)? as usize {
        let n = u64::from(u32_en(stts, 8 + i * 8)?);
        cuadros += n;
        tiempo += n * u64::from(u32_en(stts, 12 + i * 8)?);
    }
    if cuadros == 0 || tiempo == 0 || escala == 0 {
        return None;
    }
    let tkhd = caja(trak, b"tkhd")?;
    let matriz = if tkhd.first()? == &1 { 52 } else { 40 };
    let (ancho, alto) = (u32_en(tkhd, matriz + 36)? >> 16, u32_en(tkhd, matriz + 40)? >> 16);
    // Los teléfonos graban tumbado y apuntan el giro en la matriz.
    let girado = u32_en(tkhd, matriz)? == 0;
    let (ancho, alto) = if girado { (alto, ancho) } else { (ancho, alto) };
    let duracion = tiempo as f64 / f64::from(escala);
    Some(Medidas { fps: cuadros as f64 / duracion, duracion, ancho, alto })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hacer(tipo: &[u8; 4], cuerpo: &[u8]) -> Vec<u8> {
        let mut v = (cuerpo.len() as u32 + 8).to_be_bytes().to_vec();
        v.extend(tipo);
        v.extend(cuerpo);
        v
    }

    fn numeros(valores: &[u32]) -> Vec<u8> {
        valores.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    fn video(girado: bool, cuadros: u32) -> Vec<u8> {
        let mut tkhd = vec![0; 40];
        let a = if girado { 0 } else { 0x1_0000 };
        tkhd.extend(numeros(&[a, 0, 0, 0, a, 0, 0, 0, 0x4000_0000, 1920 << 16, 1080 << 16]));
        let stbl = hacer(b"stbl", &hacer(b"stts", &numeros(&[0, 1, cuadros, 1001])));
        let mdia = [
            hacer(b"mdhd", &numeros(&[0, 0, 0, 60_000, 0, 0])),
            hacer(b"hdlr", b"\0\0\0\0\0\0\0\0vide\0\0\0\0"),
            hacer(b"minf", &stbl),
        ]
        .concat();
        let trak = [hacer(b"tkhd", &tkhd), hacer(b"mdia", &mdia)].concat();
        [
            hacer(b"ftyp", b"isom"),
            hacer(b"mdat", &[7; 100]),
            hacer(b"moov", &hacer(b"trak", &trak)),
        ]
        .concat()
    }

    fn medir_datos(nombre: &str, datos: &[u8]) -> Option<Medidas> {
        let ruta = std::env::temp_dir().join(format!("vea-mp4-{}-{nombre}", std::process::id()));
        std::fs::write(&ruta, datos).unwrap();
        let m = medir(&ruta);
        std::fs::remove_file(ruta).unwrap();
        m
    }

    #[test]
    fn lee_59_94_cuadros_y_tamano() {
        let m = medir_datos("normal", &video(false, 600)).unwrap();
        assert!((m.fps - 59.94).abs() < 0.001, "{}", m.fps);
        assert!((m.duracion - 10.01).abs() < 0.001);
        assert_eq!((m.ancho, m.alto), (1920, 1080));
    }

    #[test]
    fn respeta_el_giro_del_telefono() {
        let m = medir_datos("girado", &video(true, 600)).unwrap();
        assert_eq!((m.ancho, m.alto), (1080, 1920));
    }

    #[test]
    fn un_archivo_roto_no_rompe_el_programa() {
        let bueno = video(false, 600);
        for corte in 0..bueno.len() {
            medir_datos("roto", &bueno[..corte]);
        }
        assert_eq!(medir_datos("vacio", &video(false, 0)), None);
        assert_eq!(medir_datos("ceros", &[0; 64]), None);
        assert_eq!(medir_datos("unos", &[255; 64]), None);
    }
}
