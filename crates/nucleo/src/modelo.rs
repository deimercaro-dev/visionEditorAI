use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Error, Resultado, ahora};

pub(crate) const ESQUEMA: u32 = 1;
const TEXTO_MAXIMO: usize = 4000;
/// Se usa solo si el archivo no dice cuántos cuadros por segundo tiene.
const FPS_SUPUESTO: f64 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Abierta,
    EnCurso,
    Resuelta,
    Descartada,
}

impl Estado {
    /// Todavía espera algo del agente.
    pub fn pendiente(self) -> bool {
        matches!(self, Self::Abierta | Self::EnCurso)
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Abierta => "abierta",
            Self::EnCurso => "en curso",
            Self::Resuelta => "resuelta",
            Self::Descartada => "descartada",
        }
    }
}

/// Rectángulo dentro del cuadro. Va de 0 a 1 para no depender de la resolución.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Zona {
    pub x: f64,
    pub y: f64,
    pub ancho: f64,
    pub alto: f64,
}

impl Zona {
    fn validar(self) -> Resultado<Self> {
        let todo = [self.x, self.y, self.ancho, self.alto];
        let dentro = todo.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
            && self.ancho > 0.0
            && self.alto > 0.0
            && self.x + self.ancho <= 1.000_001
            && self.y + self.alto <= 1.000_001;
        if dentro {
            Ok(self)
        } else {
            Err(Error::Peticion(
                "La zona debe quedar dentro del cuadro, con valores de 0 a 1.".into(),
            ))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Medidas {
    pub fps: f64,
    pub duracion: f64,
    pub ancho: u32,
    pub alto: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mensaje {
    pub autor: String,
    pub texto: String,
    pub fecha: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub id: u32,
    /// Versión del video sobre la que se escribió.
    pub version: u32,
    pub desde: f64,
    pub hasta: Option<f64>,
    pub cuadro: u64,
    pub zona: Option<Zona>,
    pub texto: String,
    pub autor: String,
    pub estado: Estado,
    pub mensajes: Vec<Mensaje>,
    /// Versión donde quedó corregida.
    pub resuelta_en: Option<u32>,
    pub fecha: u64,
}

/// Lo que escribe quien crea la nota. El resto lo pone el proyecto.
#[derive(Debug, Clone, Deserialize)]
pub struct NuevaNota {
    /// Sin indicar, la última.
    #[serde(default)]
    pub version: Option<u32>,
    pub desde: f64,
    #[serde(default)]
    pub hasta: Option<f64>,
    #[serde(default)]
    pub zona: Option<Zona>,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Version {
    pub numero: u32,
    pub ruta: PathBuf,
    pub autor: String,
    pub resumen: String,
    pub fecha: u64,
    /// Vacío si el formato no es MP4 o MOV.
    pub medidas: Option<Medidas>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proyecto {
    pub esquema: u32,
    /// Sube con cada cambio: sirve para saber si hay algo nuevo.
    pub revision: u64,
    pub nombre: String,
    pub versiones: Vec<Version>,
    pub notas: Vec<Nota>,
    pub siguiente_nota: u32,
}

impl Proyecto {
    pub(crate) fn nuevo(nombre: String) -> Self {
        Self {
            esquema: ESQUEMA,
            revision: 0,
            nombre,
            versiones: Vec::new(),
            notas: Vec::new(),
            siguiente_nota: 1,
        }
    }

    pub fn ultima_version(&self) -> Option<&Version> {
        self.versiones.last()
    }

    pub fn version(&self, numero: u32) -> Resultado<&Version> {
        self.versiones
            .iter()
            .find(|v| v.numero == numero)
            .ok_or_else(|| Error::Peticion(format!("No existe la versión {numero}.")))
    }

    pub fn nota(&self, id: u32) -> Resultado<&Nota> {
        self.notas.iter().find(|n| n.id == id).ok_or_else(|| sin_nota(id))
    }

    fn nota_mut(&mut self, id: u32) -> Resultado<&mut Nota> {
        self.notas.iter_mut().find(|n| n.id == id).ok_or_else(|| sin_nota(id))
    }

    pub fn crear_nota(&mut self, nueva: NuevaNota, autor: &str) -> Resultado<Nota> {
        let version = match nueva.version {
            Some(n) => self.version(n)?,
            None => self
                .ultima_version()
                .ok_or_else(|| Error::Peticion("El proyecto no tiene ningún video.".into()))?,
        };
        let limite = version.medidas.map_or(f64::INFINITY, |m| m.duracion);
        let fps = version.medidas.map_or(FPS_SUPUESTO, |m| m.fps);
        let numero = version.numero;
        if !nueva.desde.is_finite() || nueva.desde < 0.0 || nueva.desde > limite {
            return Err(Error::Peticion(format!(
                "El segundo {} queda fuera del video.",
                nueva.desde
            )));
        }
        if nueva.hasta.is_some_and(|h| !h.is_finite() || h <= nueva.desde) {
            return Err(Error::Peticion("El final del tramo debe ir después del inicio.".into()));
        }
        let nota = Nota {
            id: self.siguiente_nota,
            version: numero,
            desde: nueva.desde,
            hasta: nueva.hasta.map(|h| h.min(limite)),
            cuadro: cuadro_en(nueva.desde, fps),
            zona: nueva.zona.map(Zona::validar).transpose()?,
            texto: limpiar(&nueva.texto)?,
            autor: autor.to_owned(),
            estado: Estado::Abierta,
            mensajes: Vec::new(),
            resuelta_en: None,
            fecha: ahora(),
        };
        self.siguiente_nota += 1;
        self.notas.push(nota.clone());
        Ok(nota)
    }

    /// El agente avisa de que está con ella, para que otro no la repita.
    pub fn tomar_nota(&mut self, id: u32, autor: &str) -> Resultado<()> {
        let nota = self.nota_mut(id)?;
        if nota.estado != Estado::Abierta {
            return Err(Error::Peticion(format!(
                "La nota {id} está {}; solo se puede tomar una abierta.",
                nota.estado.nombre()
            )));
        }
        nota.estado = Estado::EnCurso;
        nota.mensajes.push(mensaje(autor, "Estoy con esta nota."));
        Ok(())
    }

    pub fn responder_nota(&mut self, id: u32, autor: &str, texto: &str) -> Resultado<()> {
        let texto = limpiar(texto)?;
        self.nota_mut(id)?.mensajes.push(mensaje(autor, &texto));
        Ok(())
    }

    pub fn resolver_nota(
        &mut self,
        id: u32,
        autor: &str,
        resumen: &str,
        version: Option<u32>,
    ) -> Resultado<()> {
        let resumen = limpiar(resumen)?;
        if let Some(n) = version {
            self.version(n)?;
        }
        let nota = self.nota_mut(id)?;
        if !nota.estado.pendiente() {
            return Err(Error::Peticion(format!("La nota {id} ya está {}.", nota.estado.nombre())));
        }
        nota.estado = Estado::Resuelta;
        nota.resuelta_en = version;
        nota.mensajes.push(mensaje(autor, &resumen));
        Ok(())
    }

    pub fn descartar_nota(&mut self, id: u32) -> Resultado<()> {
        self.nota_mut(id)?.estado = Estado::Descartada;
        Ok(())
    }

    pub fn reabrir_nota(&mut self, id: u32) -> Resultado<()> {
        let nota = self.nota_mut(id)?;
        nota.estado = Estado::Abierta;
        nota.resuelta_en = None;
        Ok(())
    }

    pub fn agregar_version(
        &mut self,
        ruta: &Path,
        autor: &str,
        resumen: &str,
        medidas: Option<Medidas>,
    ) -> Resultado<Version> {
        if self.versiones.iter().any(|v| v.ruta == ruta) {
            return Err(Error::Peticion(
                "Ese archivo ya es una versión. Guarda la nueva con otro nombre para poder comparar."
                    .into(),
            ));
        }
        let version = Version {
            numero: self.ultima_version().map_or(1, |v| v.numero + 1),
            ruta: ruta.to_owned(),
            autor: autor.to_owned(),
            resumen: resumen.trim().to_owned(),
            fecha: ahora(),
            medidas,
        };
        self.versiones.push(version.clone());
        Ok(version)
    }
}

/// Cuadro que se ve en ese segundo. El margen absorbe el redondeo de los decimales.
fn cuadro_en(segundo: f64, fps: f64) -> u64 {
    (segundo * fps + 0.01).floor().max(0.0) as u64
}

fn mensaje(autor: &str, texto: &str) -> Mensaje {
    Mensaje { autor: autor.to_owned(), texto: texto.to_owned(), fecha: ahora() }
}

fn sin_nota(id: u32) -> Error {
    Error::Peticion(format!("No existe la nota {id}."))
}

fn limpiar(texto: &str) -> Resultado<String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Error::Peticion("Falta el texto.".into()));
    }
    if texto.chars().count() > TEXTO_MAXIMO {
        return Err(Error::Peticion(format!("El texto pasa de {TEXTO_MAXIMO} letras.")));
    }
    Ok(texto.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proyecto() -> Proyecto {
        let mut p = Proyecto::nuevo("reel".into());
        let m = Medidas { fps: 60.0, duracion: 24.0, ancho: 1080, alto: 1920 };
        p.agregar_version(Path::new("reel.mp4"), "Deimer", "", Some(m)).unwrap();
        p
    }

    fn nueva(desde: f64, hasta: Option<f64>, zona: Option<Zona>) -> NuevaNota {
        NuevaNota { version: None, desde, hasta, zona, texto: " Frena antes ".into() }
    }

    #[test]
    fn la_nota_guarda_el_cuadro_exacto() {
        let mut p = proyecto();
        let n = p.crear_nota(nueva(10.5, Some(13.62), None), "Deimer").unwrap();
        assert_eq!((n.id, n.cuadro, n.version), (1, 630, 1));
        assert_eq!(n.texto, "Frena antes");
        // 7/60 no es exacto en binario: no debe caer en el cuadro anterior.
        assert_eq!(p.crear_nota(nueva(7.0 / 60.0, None, None), "Deimer").unwrap().cuadro, 7);
    }

    #[test]
    fn rechaza_lo_que_no_cabe_en_el_video() {
        let mut p = proyecto();
        let fuera = Zona { x: 0.9, y: 0.1, ancho: 0.3, alto: 0.1 };
        assert!(p.crear_nota(nueva(25.0, None, None), "Deimer").is_err());
        assert!(p.crear_nota(nueva(-1.0, None, None), "Deimer").is_err());
        assert!(p.crear_nota(nueva(f64::NAN, None, None), "Deimer").is_err());
        assert!(p.crear_nota(nueva(5.0, Some(4.0), None), "Deimer").is_err());
        assert!(p.crear_nota(nueva(5.0, None, Some(fuera)), "Deimer").is_err());
        let vacia = NuevaNota { texto: "  ".into(), ..nueva(5.0, None, None) };
        assert!(p.crear_nota(vacia, "Deimer").is_err());
        assert!(p.notas.is_empty());
        assert_eq!(p.siguiente_nota, 1);
    }

    #[test]
    fn una_nota_la_toma_un_solo_agente() {
        let mut p = proyecto();
        p.crear_nota(nueva(1.0, None, None), "Deimer").unwrap();
        p.tomar_nota(1, "Claude").unwrap();
        assert!(p.tomar_nota(1, "Gemini").is_err());
        assert_eq!(p.nota(1).unwrap().mensajes[0].autor, "Claude");
    }

    #[test]
    fn resolver_y_reabrir() {
        let mut p = proyecto();
        p.crear_nota(nueva(1.0, None, None), "Deimer").unwrap();
        assert!(p.resolver_nota(1, "Claude", "Listo", Some(2)).is_err());
        p.agregar_version(Path::new("reel-v2.mp4"), "Claude", "Freno antes", None).unwrap();
        p.resolver_nota(1, "Claude", "Listo", Some(2)).unwrap();
        assert_eq!(p.nota(1).unwrap().resuelta_en, Some(2));
        assert!(p.resolver_nota(1, "Claude", "Otra vez", None).is_err());
        p.reabrir_nota(1).unwrap();
        assert_eq!(p.nota(1).unwrap().estado, Estado::Abierta);
        assert_eq!(p.nota(1).unwrap().resuelta_en, None);
    }

    #[test]
    fn no_repite_el_mismo_archivo_como_version() {
        let mut p = proyecto();
        assert!(p.agregar_version(Path::new("reel.mp4"), "Claude", "", None).is_err());
    }
}
