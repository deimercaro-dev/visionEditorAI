//! Núcleo de visionEditorAI: qué es un proyecto y cómo se guarda.
//!
//! La interfaz y el servidor MCP usan estas mismas órdenes. Ninguno escribe el
//! archivo del proyecto por su cuenta.

mod activo;
mod almacen;
mod error;
mod modelo;
mod mp4;

pub use activo::{marcar_activo, proyecto_activo};
pub use almacen::Almacen;
pub use error::{Error, Resultado};
pub use modelo::{Estado, Medidas, Mensaje, Nota, NuevaNota, Proyecto, Version, Zona};
pub use mp4::medir;

/// Segundos desde 1970. Las fechas se guardan así y la interfaz les da formato.
pub(crate) fn ahora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
