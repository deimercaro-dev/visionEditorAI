# 🎬 visionEditorAI

Editor de video abierto, con núcleo en Rust, donde señalas un cuadro, dices qué cambiar y un agente lo corrige.

> 🚧 **En desarrollo.** Ya funciona la [revisión por cuadro](docs/revision.md). Aún no hay versión publicada.

```mermaid
flowchart LR
    A["📌 Señalas"] --> B["💬 Comentas"] --> C["🤖 El agente corrige"] --> D["🔁 Comparas"]
```

![Comparación de dos versiones con una nota resuelta](docs/imagenes/comparar.png)

*Un video de prueba: a la izquierda, antes; a la derecha, la versión que añadió el agente.*

| Documento | Contenido |
|---|---|
| [docs/revision.md](docs/revision.md) | Cómo dejar notas y conectar un agente |
| [PLAN.md](PLAN.md) | Idea, arquitectura, etapas y decisiones |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Ramas, commits y reglas para reutilizar código |

## Probarlo

Solo para Windows, por ahora.

1. Entra en [Actions](https://github.com/deimercaro-dev/visionEditorAI/actions/workflows/comprobar.yml) con tu cuenta de GitHub y abre la última ejecución correcta.
2. Descarga **visionEditorAI-windows** y descomprímelo en una carpeta fija.
3. Abre `visionEditorAI.exe`. No se instala nada.

> [!NOTE]
> El programa no está firmado, así que Windows puede mostrar un aviso la primera vez.

## Cómo está hecho

```mermaid
flowchart TB
    UI["interfaz/<br/>TypeScript"] --> APP["app/<br/>Ventana con Tauri"]
    AG["🤖 Agente"] --> MCP["crates/mcp/<br/>Servidor MCP"]
    APP --> N["crates/nucleo/<br/>Proyecto, notas y versiones"]
    MCP --> N
    N --> D[("proyecto.json")]
```

Para compilarlo, mira la [guía](CONTRIBUTING.md#compilar).

## Licencia

[MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE), a tu elección.
