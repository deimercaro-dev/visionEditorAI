use std::{fs, path::PathBuf};

use base64::{Engine, engine::general_purpose::STANDARD};
use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};
use vision_nucleo::{Almacen, Estado, Resultado, proyecto_activo};

#[derive(Clone)]
pub struct Servidor {
    autor: String,
    proyecto: Option<PathBuf>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct Listar {
    /// true para ver también las resueltas y descartadas.
    #[serde(default)]
    todas: bool,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct Id {
    /// Número de la nota.
    id: u32,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct Responder {
    /// Número de la nota.
    id: u32,
    /// Pregunta o comentario para la persona, breve y en su idioma.
    texto: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct Resolver {
    /// Número de la nota.
    id: u32,
    /// Qué cambiaste, en una frase.
    resumen: String,
    /// Número de la versión donde se ve corregido, el que devolvió agregar_version.
    #[serde(default)]
    version: Option<u32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct NuevaVersion {
    /// Ruta completa del video nuevo. No reutilices el archivo de otra versión.
    ruta: String,
    /// Qué cambia respecto a la anterior, en una frase.
    resumen: String,
}

#[tool_router]
impl Servidor {
    pub fn nuevo(autor: String, proyecto: Option<PathBuf>) -> Self {
        Self { autor, proyecto }
    }

    /// Se busca en cada llamada: la persona puede abrir otro video entre medias.
    fn almacen(&self) -> Resultado<Almacen> {
        self.proyecto.as_deref().map_or_else(proyecto_activo, Almacen::abrir_carpeta)
    }

    #[tool(
        description = "Muestra el proyecto abierto: nombre, versiones del video con su ruta, medidas y cuántas notas esperan.",
        annotations(read_only_hint = true)
    )]
    fn ver_proyecto(&self) -> CallToolResult {
        responder(self.almacen().and_then(|a| {
            let p = a.leer()?;
            let contar = |e| p.notas.iter().filter(|n| n.estado == e).count();
            Ok(serde_json::json!({
                "nombre": p.nombre,
                "carpeta": a.carpeta(),
                "versiones": p.versiones,
                "notas_abiertas": contar(Estado::Abierta),
                "notas_en_curso": contar(Estado::EnCurso),
            }))
        }))
    }

    #[tool(
        description = "Lista las notas que esperan un cambio, en orden de aparición en el video.",
        annotations(read_only_hint = true)
    )]
    fn listar_notas(&self, Parameters(p): Parameters<Listar>) -> CallToolResult {
        responder(self.almacen().and_then(|a| a.leer()).map(|proyecto| {
            let mut notas = proyecto.notas;
            notas.retain(|n| p.todas || n.estado.pendiente());
            notas.sort_by(|a, b| a.desde.total_cmp(&b.desde));
            notas
        }))
    }

    #[tool(
        description = "Muestra una nota con la imagen del cuadro. La zona señalada sale con un recuadro amarillo, que no forma parte del video.",
        annotations(read_only_hint = true)
    )]
    fn ver_nota(&self, Parameters(Id { id }): Parameters<Id>) -> CallToolResult {
        let leida = self.almacen().and_then(|a| {
            let nota = a.leer()?.nota(id)?.clone();
            Ok((nota, fs::read(a.imagen_nota(id)).ok()))
        });
        match leida {
            Ok((nota, imagen)) => {
                let mut partes = vec![texto_json(&nota)];
                partes
                    .extend(imagen.map(|i| ContentBlock::image(STANDARD.encode(i), "image/jpeg")));
                CallToolResult::success(partes)
            }
            Err(e) => fallo(&e),
        }
    }

    #[tool(description = "Avisa de que empiezas con una nota, para que otro agente no la repita.")]
    fn tomar_nota(&self, Parameters(Id { id }): Parameters<Id>) -> CallToolResult {
        self.cambiar_nota(id, |p| p.tomar_nota(id, &self.autor))
    }

    #[tool(
        description = "Escribe en la conversación de una nota, por ejemplo para preguntar si algo no está claro. No la cierra."
    )]
    fn responder_nota(&self, Parameters(r): Parameters<Responder>) -> CallToolResult {
        self.cambiar_nota(r.id, |p| p.responder_nota(r.id, &self.autor, &r.texto))
    }

    #[tool(
        description = "Añade al editor el video ya corregido, para que la persona compare. Devuelve el número de versión."
    )]
    fn agregar_version(&self, Parameters(v): Parameters<NuevaVersion>) -> CallToolResult {
        responder(
            self.almacen()
                .and_then(|a| a.agregar_version(v.ruta.as_ref(), &self.autor, &v.resumen)),
        )
    }

    #[tool(
        description = "Marca una nota como resuelta. Hazlo cuando el cambio esté hecho y comprobado, indicando la versión donde se ve."
    )]
    fn resolver_nota(&self, Parameters(r): Parameters<Resolver>) -> CallToolResult {
        self.cambiar_nota(r.id, |p| p.resolver_nota(r.id, &self.autor, &r.resumen, r.version))
    }

    fn cambiar_nota(
        &self,
        id: u32,
        cambio: impl FnOnce(&mut vision_nucleo::Proyecto) -> Resultado<()>,
    ) -> CallToolResult {
        responder(self.almacen().and_then(|a| {
            a.modificar(|p| {
                cambio(p)?;
                p.nota(id).cloned()
            })
        }))
    }
}

#[tool_handler(
    name = "visioneditorai",
    instructions = "visionEditorAI guarda las notas que una persona deja sobre cuadros, zonas o tramos de un video. \
Flujo: listar_notas; por cada una, ver_nota y tomar_nota; cambia SOLO lo que pide la nota; exporta el video con un nombre nuevo; \
agregar_version una sola vez por exportación; resolver_nota con ese número de versión. \
Si una nota no está clara, usa responder_nota y sigue con las demás. \
Los tiempos van en segundos y la zona en fracciones de 0 a 1 desde la esquina superior izquierda."
)]
impl ServerHandler for Servidor {}

/// Un fallo se devuelve como respuesta para que el agente lo lea y corrija.
fn responder(resultado: Resultado<impl Serialize>) -> CallToolResult {
    match resultado {
        Ok(valor) => CallToolResult::success(vec![texto_json(&valor)]),
        Err(e) => fallo(&e),
    }
}

fn fallo(error: &impl ToString) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(error.to_string())])
}

fn texto_json(valor: &impl Serialize) -> ContentBlock {
    ContentBlock::text(serde_json::to_string_pretty(valor).unwrap_or_else(|e| e.to_string()))
}
