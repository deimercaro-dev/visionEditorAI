//! Habla con el programa real, igual que lo haría un agente.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use serde_json::{Value, json};
use vision_nucleo::{Almacen, Estado, NuevaNota};

struct Agente {
    proceso: Child,
    entrada: ChildStdin,
    salida: BufReader<ChildStdout>,
    id: u64,
}

impl Agente {
    fn conectar(proyecto: &std::path::Path) -> Self {
        let mut proceso = Command::new(env!("CARGO_BIN_EXE_vision-mcp"))
            .args(["--autor", "Claude", "--proyecto"])
            .arg(proyecto)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let entrada = proceso.stdin.take().unwrap();
        let salida = BufReader::new(proceso.stdout.take().unwrap());
        let mut agente = Self { proceso, entrada, salida, id: 0 };
        let datos = agente.pedir(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "prueba", "version": "0" }
            }),
        );
        assert_eq!(datos["result"]["serverInfo"]["name"], "visioneditorai");
        writeln!(
            agente.entrada,
            "{}",
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
        )
        .unwrap();
        agente
    }

    fn pedir(&mut self, metodo: &str, params: Value) -> Value {
        self.id += 1;
        let peticion =
            json!({ "jsonrpc": "2.0", "id": self.id, "method": metodo, "params": params });
        writeln!(self.entrada, "{peticion}").unwrap();
        let mut linea = String::new();
        self.salida.read_line(&mut linea).unwrap();
        serde_json::from_str(&linea).unwrap()
    }

    /// Devuelve las partes de la respuesta y si fue un fallo.
    fn usar(&mut self, herramienta: &str, args: Value) -> (Vec<Value>, bool) {
        let r = self.pedir("tools/call", json!({ "name": herramienta, "arguments": args }));
        let fallo = r["result"]["isError"].as_bool().unwrap_or(false);
        (r["result"]["content"].as_array().expect("sin contenido").clone(), fallo)
    }

    fn json(&mut self, herramienta: &str, args: Value) -> Value {
        let (partes, fallo) = self.usar(herramienta, args);
        let texto = partes[0]["text"].as_str().unwrap();
        assert!(!fallo, "{herramienta}: {texto}");
        serde_json::from_str(texto).unwrap()
    }
}

impl Drop for Agente {
    fn drop(&mut self) {
        let _ = self.proceso.kill();
        let _ = self.proceso.wait();
    }
}

fn carpeta() -> PathBuf {
    let ruta = std::env::temp_dir().join(format!("vea-mcp-{}", std::process::id()));
    let _ = fs::remove_dir_all(&ruta);
    fs::create_dir_all(&ruta).unwrap();
    ruta
}

#[test]
fn un_agente_atiende_una_nota_de_principio_a_fin() {
    let dir = carpeta();
    let (video, corregido) = (dir.join("reel.mp4"), dir.join("reel-v2.mp4"));
    fs::write(&video, b"video").unwrap();
    fs::write(&corregido, b"video corregido").unwrap();
    let almacen = Almacen::abrir_video(&video, "Deimer").unwrap();
    let nota = NuevaNota {
        version: None,
        desde: 10.5,
        hasta: Some(13.62),
        zona: None,
        texto: "Frena antes".into(),
    };
    almacen.crear_nota(nota, "Deimer", Some(b"imagen")).unwrap();

    let mut agente = Agente::conectar(almacen.carpeta());
    let lista = agente.pedir("tools/list", json!({}));
    assert_eq!(lista["result"]["tools"].as_array().unwrap().len(), 7);

    let notas = agente.json("listar_notas", json!({}));
    assert_eq!(notas[0]["texto"], "Frena antes");
    let (partes, _) = agente.usar("ver_nota", json!({ "id": 1 }));
    assert_eq!((&partes[1]["type"], &partes[1]["data"]), (&json!("image"), &json!("aW1hZ2Vu")));

    assert_eq!(agente.json("tomar_nota", json!({ "id": 1 }))["estado"], "en_curso");
    assert!(agente.usar("tomar_nota", json!({ "id": 1 })).1, "no se puede tomar dos veces");
    assert!(agente.usar("ver_nota", json!({ "id": 99 })).1);
    let repetida = json!({ "ruta": video, "resumen": "x" });
    assert!(agente.usar("agregar_version", repetida).1, "el original no es una versión nueva");

    let version = agente.json(
        "agregar_version",
        json!({ "ruta": corregido, "resumen": "Freno antes" }),
    );
    assert_eq!(version["numero"], 2);
    agente.json("resolver_nota", json!({ "id": 1, "resumen": "Listo", "version": 2 }));
    assert_eq!(agente.json("listar_notas", json!({})), json!([]));

    let proyecto = almacen.leer().unwrap();
    assert_eq!(proyecto.notas[0].estado, Estado::Resuelta);
    assert_eq!(proyecto.notas[0].mensajes.last().unwrap().autor, "Claude");
    drop(agente);
    fs::remove_dir_all(dir).unwrap();
}
