use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use crate::{Error, Medidas, Nota, NuevaNota, Proyecto, Resultado, Version, modelo::ESQUEMA, mp4};

const EXTENSION: &str = "visioneditor";
const ARCHIVO: &str = "proyecto.json";
const VIDEOS: [&str; 4] = ["mp4", "mov", "m4v", "webm"];

/// Un proyecto en el disco: una carpeta junto al video.
///
/// ```text
/// reel.mp4
/// reel.visioneditor/
///   proyecto.json
///   notas/1.jpg
/// ```
#[derive(Debug, Clone)]
pub struct Almacen {
    carpeta: PathBuf,
}

impl Almacen {
    /// Abre el proyecto de un video, o lo crea si es la primera vez.
    pub fn abrir_video(video: &Path, autor: &str) -> Resultado<Self> {
        let video = comprobar_video(video)?;
        if let Some(existente) = buscar_proyecto(&video) {
            return Ok(existente);
        }
        let nombre = video
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .ok_or_else(|| Error::Peticion("El video no tiene nombre.".into()))?;
        // Se compone a mano: con_extension("reel.v2") se comería el ".v2".
        let carpeta = video.with_file_name(format!("{nombre}.{EXTENSION}"));
        let almacen = Self { carpeta };
        if almacen.archivo().exists() {
            return Err(Error::Peticion(format!(
                "Ya hay un proyecto en {} y es de otro video. Cambia el nombre del video.",
                almacen.carpeta.display()
            )));
        }
        fs::create_dir_all(almacen.carpeta.join("notas"))
            .map_err(Error::disco("crear la carpeta del proyecto"))?;
        let mut proyecto = Proyecto::nuevo(nombre);
        proyecto.agregar_version(&video, autor, "Primera versión", mp4::medir(&video))?;
        almacen.escribir(&proyecto)?;
        Ok(almacen)
    }

    pub fn abrir_carpeta(carpeta: &Path) -> Resultado<Self> {
        let almacen = Self { carpeta: carpeta.to_owned() };
        almacen.leer()?;
        Ok(almacen)
    }

    pub fn carpeta(&self) -> &Path {
        &self.carpeta
    }

    fn archivo(&self) -> PathBuf {
        self.carpeta.join(ARCHIVO)
    }

    /// Imagen del cuadro con la zona marcada. Puede no existir.
    pub fn imagen_nota(&self, id: u32) -> PathBuf {
        self.carpeta.join("notas").join(format!("{id}.jpg"))
    }

    pub fn leer(&self) -> Resultado<Proyecto> {
        let texto = fs::read_to_string(self.archivo())
            .map_err(Error::disco(format!("leer el proyecto {}", self.carpeta.display())))?;
        let proyecto: Proyecto = serde_json::from_str(&texto)
            .map_err(|e| Error::Formato(format!("El archivo del proyecto está dañado: {e}")))?;
        if proyecto.esquema > ESQUEMA {
            return Err(Error::Formato(
                "El proyecto se hizo con una versión más nueva de visionEditorAI.".into(),
            ));
        }
        Ok(proyecto)
    }

    /// Lee, cambia y guarda sin que otro programa pueda colarse en medio.
    /// Si el cambio falla, no se guarda nada.
    pub fn modificar<T>(
        &self,
        cambio: impl FnOnce(&mut Proyecto) -> Resultado<T>,
    ) -> Resultado<T> {
        let candado = File::create(self.carpeta.join("candado"))
            .map_err(Error::disco("bloquear el proyecto"))?;
        // Se suelta solo al cerrar el archivo, también si el programa se cae.
        candado.lock().map_err(Error::disco("bloquear el proyecto"))?;
        let mut proyecto = self.leer()?;
        let resultado = cambio(&mut proyecto)?;
        proyecto.revision += 1;
        self.escribir(&proyecto)?;
        Ok(resultado)
    }

    /// Escribe aparte y luego cambia el nombre: un corte de luz no deja el archivo a medias.
    fn escribir(&self, proyecto: &Proyecto) -> Resultado<()> {
        let texto = serde_json::to_string_pretty(proyecto)
            .map_err(|e| Error::Formato(format!("No se pudo preparar el proyecto: {e}")))?;
        let temporal = self.carpeta.join("proyecto.nuevo");
        fs::write(&temporal, texto).map_err(Error::disco("guardar el proyecto"))?;
        // Un antivirus puede retener el archivo un instante en Windows.
        for espera in [10, 40, 160] {
            if fs::rename(&temporal, self.archivo()).is_ok() {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(espera));
        }
        fs::rename(&temporal, self.archivo()).map_err(Error::disco("guardar el proyecto"))
    }

    pub fn crear_nota(
        &self,
        nueva: NuevaNota,
        autor: &str,
        imagen: Option<&[u8]>,
    ) -> Resultado<Nota> {
        self.modificar(|p| {
            let nota = p.crear_nota(nueva, autor)?;
            if let Some(datos) = imagen {
                fs::write(self.imagen_nota(nota.id), datos)
                    .map_err(Error::disco("guardar la imagen de la nota"))?;
            }
            Ok(nota)
        })
    }

    pub fn borrar_nota(&self, id: u32) -> Resultado<()> {
        self.modificar(|p| {
            p.nota(id)?;
            p.notas.retain(|n| n.id != id);
            Ok(())
        })?;
        // La nota ya no existe: si la imagen no se puede borrar, solo ocupa espacio.
        let _ = fs::remove_file(self.imagen_nota(id));
        Ok(())
    }

    pub fn agregar_version(&self, video: &Path, autor: &str, resumen: &str) -> Resultado<Version> {
        let video = comprobar_video(video)?;
        let medidas: Option<Medidas> = mp4::medir(&video);
        self.modificar(|p| p.agregar_version(&video, autor, resumen, medidas))
    }
}

fn comprobar_video(video: &Path) -> Resultado<PathBuf> {
    let ruta = std::path::absolute(video).map_err(Error::disco("entender la ruta del video"))?;
    if !ruta.is_file() {
        return Err(Error::Peticion(format!("No encuentro el video {}.", ruta.display())));
    }
    let valido = ruta
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| VIDEOS.contains(&e.to_ascii_lowercase().as_str()));
    if valido {
        Ok(ruta)
    } else {
        Err(Error::Peticion("Ese archivo no es un video MP4, MOV, M4V o WebM.".into()))
    }
}

/// Busca en la misma carpeta un proyecto que ya tenga este video como versión.
fn buscar_proyecto(video: &Path) -> Option<Almacen> {
    fs::read_dir(video.parent()?)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|p| Almacen::abrir_carpeta(&p).ok())
        .find(|a| a.leer().is_ok_and(|p| p.versiones.iter().any(|v| v.ruta == video)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Carpeta propia por prueba; se borra al terminar.
    struct Carpeta(PathBuf);

    impl Carpeta {
        fn nueva(nombre: &str) -> Self {
            let ruta = std::env::temp_dir().join(format!("vea-{}-{nombre}", std::process::id()));
            let _ = fs::remove_dir_all(&ruta);
            fs::create_dir_all(&ruta).unwrap();
            Self(ruta)
        }

        fn video(&self, nombre: &str) -> PathBuf {
            let ruta = self.0.join(nombre);
            fs::write(&ruta, b"no es un video de verdad").unwrap();
            ruta
        }
    }

    impl Drop for Carpeta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn nota(desde: f64) -> NuevaNota {
        NuevaNota { version: None, desde, hasta: None, zona: None, texto: "Nota".into() }
    }

    #[test]
    fn vuelve_al_mismo_proyecto_desde_cualquier_version() {
        let c = Carpeta::nueva("versiones");
        let a = Almacen::abrir_video(&c.video("reel.mp4"), "Deimer").unwrap();
        a.crear_nota(nota(1.0), "Deimer", Some(b"imagen")).unwrap();
        let v2 = c.video("reel-v2.mp4");
        assert_eq!(a.agregar_version(&v2, "Claude", "Freno antes").unwrap().numero, 2);
        let b = Almacen::abrir_video(&v2, "Deimer").unwrap();
        assert_eq!(b.carpeta(), a.carpeta());
        assert_eq!(b.leer().unwrap().notas.len(), 1);
        assert_eq!(fs::read(b.imagen_nota(1)).unwrap(), b"imagen");
    }

    #[test]
    fn varios_a_la_vez_no_pierden_notas() {
        let c = Carpeta::nueva("a-la-vez");
        let a = Almacen::abrir_video(&c.video("reel.mp4"), "Deimer").unwrap();
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for i in 0..10 {
                        a.crear_nota(nota(f64::from(i)), "Agente", None).unwrap();
                    }
                });
            }
        });
        let p = a.leer().unwrap();
        let mut ids: Vec<u32> = p.notas.iter().map(|n| n.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=80).collect::<Vec<_>>());
        assert_eq!(p.revision, 80);
    }

    #[test]
    fn un_cambio_fallido_no_guarda_nada() {
        let c = Carpeta::nueva("fallido");
        let a = Almacen::abrir_video(&c.video("reel.mp4"), "Deimer").unwrap();
        let antes = a.leer().unwrap();
        assert!(a.crear_nota(nota(-3.0), "Deimer", Some(b"x")).is_err());
        assert_eq!(a.leer().unwrap(), antes);
        assert!(!a.imagen_nota(1).exists());
    }

    #[test]
    fn borrar_quita_nota_e_imagen_y_no_reutiliza_el_numero() {
        let c = Carpeta::nueva("borrar");
        let a = Almacen::abrir_video(&c.video("reel.mp4"), "Deimer").unwrap();
        a.crear_nota(nota(1.0), "Deimer", Some(b"x")).unwrap();
        a.borrar_nota(1).unwrap();
        assert!(!a.imagen_nota(1).exists());
        assert!(a.borrar_nota(1).is_err());
        assert_eq!(a.crear_nota(nota(1.0), "Deimer", None).unwrap().id, 2);
    }

    #[test]
    fn rechaza_lo_que_no_es_video() {
        let c = Carpeta::nueva("tipos");
        assert!(Almacen::abrir_video(&c.video("notas.txt"), "Deimer").is_err());
        assert!(Almacen::abrir_video(&c.0.join("no-existe.mp4"), "Deimer").is_err());
    }

    #[test]
    fn dos_videos_con_el_mismo_nombre_no_se_mezclan() {
        let c = Carpeta::nueva("mismo-nombre");
        Almacen::abrir_video(&c.video("reel.mp4"), "Deimer").unwrap();
        assert!(Almacen::abrir_video(&c.video("reel.mov"), "Deimer").is_err());
    }
}
