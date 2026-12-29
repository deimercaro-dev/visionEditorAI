//! Órdenes que la interfaz puede pedir. Todas terminan en el núcleo.

use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use vision_nucleo::{Almacen, NuevaNota, Proyecto, marcar_activo, proyecto_activo};

/// Lo que ve la persona cuando algo falla.
type Respuesta<T> = Result<T, String>;

/// Firma de quien usa la ventana.
const AUTOR: &str = "Tú";

#[derive(Default)]
pub struct Abierto(Mutex<Option<Almacen>>);

impl Abierto {
    fn poner(&self, almacen: Almacen) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(almacen);
    }

    fn almacen(&self) -> Respuesta<Almacen> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .ok_or_else(|| "Abre primero un video.".into())
    }
}

#[derive(Serialize)]
pub struct Vista {
    carpeta: PathBuf,
    proyecto: Proyecto,
}

fn texto(error: impl ToString) -> String {
    error.to_string()
}

/// La ventana solo puede leer los videos del proyecto abierto, nada más del disco.
fn vista(app: &AppHandle, almacen: &Almacen) -> Respuesta<Vista> {
    let proyecto = almacen.leer().map_err(texto)?;
    let permisos = app.asset_protocol_scope();
    for version in &proyecto.versiones {
        permisos.allow_file(&version.ruta).map_err(texto)?;
    }
    Ok(Vista { carpeta: almacen.carpeta().to_owned(), proyecto })
}

fn abrir(app: &AppHandle, abierto: &Abierto, almacen: Almacen) -> Respuesta<Vista> {
    let vista = vista(app, &almacen)?;
    marcar_activo(&almacen).map_err(texto)?;
    abierto.poner(almacen);
    Ok(vista)
}

/// Abre el video indicado al arrancar o, si no hay, el último proyecto.
#[tauri::command(async)]
pub fn al_iniciar(app: AppHandle, abierto: State<'_, Abierto>) -> Respuesta<Option<Vista>> {
    if let Ok(almacen) = abierto.almacen() {
        return vista(&app, &almacen).map(Some);
    }
    if let Some(video) = std::env::args_os().nth(1) {
        let almacen = Almacen::abrir_video(Path::new(&video), AUTOR).map_err(texto)?;
        return abrir(&app, &abierto, almacen).map(Some);
    }
    // Si el último proyecto ya no está, se empieza sin ninguno.
    Ok(proyecto_activo().ok().and_then(|a| abrir(&app, &abierto, a).ok()))
}

fn preguntar_video(app: &AppHandle, titulo: &str) -> Respuesta<Option<PathBuf>> {
    app.dialog()
        .file()
        .set_title(titulo)
        .add_filter("Video", &["mp4", "mov", "m4v", "webm"])
        .blocking_pick_file()
        .map(|r| r.into_path().map_err(texto))
        .transpose()
}

#[tauri::command(async)]
pub fn elegir_video(app: AppHandle, abierto: State<'_, Abierto>) -> Respuesta<Option<Vista>> {
    let Some(video) = preguntar_video(&app, "Abrir un video")? else { return Ok(None) };
    let almacen = Almacen::abrir_video(&video, AUTOR).map_err(texto)?;
    abrir(&app, &abierto, almacen).map(Some)
}

#[tauri::command(async)]
pub fn elegir_version(app: AppHandle, abierto: State<'_, Abierto>) -> Respuesta<Option<Vista>> {
    let almacen = abierto.almacen()?;
    let Some(video) = preguntar_video(&app, "Añadir otra versión")? else { return Ok(None) };
    almacen.agregar_version(&video, AUTOR, "").map_err(texto)?;
    vista(&app, &almacen).map(Some)
}

/// Devuelve algo solo si el proyecto cambió desde la revisión que ya tiene la interfaz.
#[tauri::command(async)]
pub fn leer(
    app: AppHandle,
    abierto: State<'_, Abierto>,
    revision: u64,
) -> Respuesta<Option<Vista>> {
    let actual = vista(&app, &abierto.almacen()?)?;
    Ok((actual.proyecto.revision != revision).then_some(actual))
}

/// `imagen` es el cuadro en JPEG, en base64.
#[tauri::command(async)]
pub fn crear_nota(
    app: AppHandle,
    abierto: State<'_, Abierto>,
    nota: NuevaNota,
    imagen: Option<String>,
) -> Respuesta<Vista> {
    let almacen = abierto.almacen()?;
    let imagen = imagen.map(|i| STANDARD.decode(i)).transpose().map_err(texto)?;
    almacen.crear_nota(nota, AUTOR, imagen.as_deref()).map_err(texto)?;
    vista(&app, &almacen)
}

fn cambiar(
    app: &AppHandle,
    abierto: &Abierto,
    cambio: impl FnOnce(&Almacen) -> vision_nucleo::Resultado<()>,
) -> Respuesta<Vista> {
    let almacen = abierto.almacen()?;
    cambio(&almacen).map_err(texto)?;
    vista(app, &almacen)
}

#[tauri::command(async)]
pub fn responder_nota(
    app: AppHandle,
    abierto: State<'_, Abierto>,
    id: u32,
    mensaje: String,
) -> Respuesta<Vista> {
    cambiar(&app, &abierto, |a| a.modificar(|p| p.responder_nota(id, AUTOR, &mensaje)))
}

#[tauri::command(async)]
pub fn descartar_nota(app: AppHandle, abierto: State<'_, Abierto>, id: u32) -> Respuesta<Vista> {
    cambiar(&app, &abierto, |a| a.modificar(|p| p.descartar_nota(id)))
}

#[tauri::command(async)]
pub fn reabrir_nota(app: AppHandle, abierto: State<'_, Abierto>, id: u32) -> Respuesta<Vista> {
    cambiar(&app, &abierto, |a| a.modificar(|p| p.reabrir_nota(id)))
}

#[tauri::command(async)]
pub fn borrar_nota(app: AppHandle, abierto: State<'_, Abierto>, id: u32) -> Respuesta<Vista> {
    cambiar(&app, &abierto, |a| a.borrar_nota(id))
}

/// Dónde está el servidor MCP, que se entrega junto a este programa.
#[tauri::command]
pub fn ruta_servidor() -> Respuesta<PathBuf> {
    let nombre = format!("vision-mcp{}", std::env::consts::EXE_SUFFIX);
    let ruta = std::env::current_exe().map_err(texto)?.with_file_name(nombre);
    if ruta.is_file() { Ok(ruta) } else { Err(format!("Falta el archivo {}.", ruta.display())) }
}
