use std::{env, fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Almacen, Error, Resultado};

#[derive(Serialize, Deserialize)]
struct Activo {
    carpeta: PathBuf,
}

/// En la carpeta personal y no en AppData: las apps de la tienda de Windows ven
/// una copia propia de AppData y el agente no encontraría el proyecto.
fn archivo() -> Resultado<PathBuf> {
    let base = env::var_os("VISIONEDITORAI_DATOS").map(PathBuf::from).or_else(|| {
        env::var_os("USERPROFILE")
            .or_else(|| env::var_os("HOME"))
            .map(|h| PathBuf::from(h).join(".visioneditorai"))
    });
    base.map(|b| b.join("activo.json"))
        .ok_or_else(|| Error::Peticion("No encuentro la carpeta personal.".into()))
}

/// Apunta qué proyecto está abierto en el editor, para que los agentes lo encuentren.
pub fn marcar_activo(almacen: &Almacen) -> Resultado<()> {
    let archivo = archivo()?;
    if let Some(carpeta) = archivo.parent() {
        fs::create_dir_all(carpeta).map_err(Error::disco("crear la carpeta de datos"))?;
    }
    let activo = Activo { carpeta: almacen.carpeta().to_owned() };
    let texto = serde_json::to_string_pretty(&activo)
        .map_err(|e| Error::Formato(format!("No se pudo preparar el proyecto activo: {e}")))?;
    fs::write(archivo, texto).map_err(Error::disco("guardar el proyecto activo"))
}

pub fn proyecto_activo() -> Resultado<Almacen> {
    let sin_abrir = || Error::Peticion("No hay ningún video abierto en visionEditorAI.".into());
    let texto = fs::read_to_string(archivo()?).map_err(|_| sin_abrir())?;
    let activo: Activo = serde_json::from_str(&texto).map_err(|_| sin_abrir())?;
    Almacen::abrir_carpeta(&activo.carpeta)
}
