use std::{fmt, io};

pub type Resultado<T> = Result<T, Error>;

/// Los mensajes se muestran tal cual a la persona y al agente.
#[derive(Debug)]
pub enum Error {
    /// Lo que se pidió no es válido.
    Peticion(String),
    /// Falló el disco.
    Disco { accion: String, causa: io::Error },
    /// El archivo del proyecto no se entiende.
    Formato(String),
}

impl Error {
    pub(crate) fn disco(accion: impl Into<String>) -> impl FnOnce(io::Error) -> Self {
        let accion = accion.into();
        move |causa| Self::Disco { accion, causa }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Peticion(m) | Self::Formato(m) => f.write_str(m),
            Self::Disco { accion, causa } => write!(f, "No se pudo {accion}: {causa}"),
        }
    }
}

impl std::error::Error for Error {}
