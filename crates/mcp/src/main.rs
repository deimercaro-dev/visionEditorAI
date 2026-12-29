//! Servidor MCP de visionEditorAI.
//!
//! El agente lo arranca y habla con él por la entrada y la salida estándar.
//! Por la salida solo van mensajes MCP; los avisos van por la de errores.

mod herramientas;

use std::{path::PathBuf, process::ExitCode};

use herramientas::Servidor;
use rmcp::{ServiceExt, transport::stdio};

const AYUDA: &str = "\
vision-mcp: conecta un agente con visionEditorAI

  --autor <nombre>      Nombre con el que firma el agente (por defecto, Agente)
  --proyecto <carpeta>  Proyecto .visioneditor; sin indicarlo, el que esté abierto";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let servidor = match opciones(std::env::args().skip(1)) {
        Ok(Some(servidor)) => servidor,
        Ok(None) => {
            println!("{AYUDA}");
            return ExitCode::SUCCESS;
        }
        Err(aviso) => {
            eprintln!("{aviso}\n\n{AYUDA}");
            return ExitCode::FAILURE;
        }
    };
    let resultado = async {
        servidor.serve(stdio()).await?.waiting().await?;
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    match resultado.await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vision-mcp se detuvo: {e}");
            ExitCode::FAILURE
        }
    }
}

fn opciones(mut args: impl Iterator<Item = String>) -> Result<Option<Servidor>, String> {
    let (mut autor, mut proyecto) = ("Agente".to_owned(), None);
    while let Some(arg) = args.next() {
        let mut valor = || args.next().ok_or_else(|| format!("Falta el valor de {arg}."));
        match arg.as_str() {
            "--autor" => autor = valor()?,
            "--proyecto" => proyecto = Some(PathBuf::from(valor()?)),
            "--ayuda" | "--help" | "-h" => return Ok(None),
            _ => return Err(format!("No conozco la opción {arg}.")),
        }
    }
    Ok(Some(Servidor::nuevo(autor, proyecto)))
}
