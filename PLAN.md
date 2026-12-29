# 🎬 Plan del editor

> **Estado:** propuesta, pendiente de la aprobación de Deimer. No hay código escrito.
> **Datos revisados el 29-12-2026** en repositorios, licencias y páginas oficiales. Lo que no pude comprobar está marcado con ⚠️.

## 1. La idea en una frase

Un programa de escritorio donde **señalas un cuadro del video, dices qué no te gusta y el agente cambia solo eso**, con varios agentes trabajando a la vez en el mismo proyecto.

```mermaid
flowchart LR
    A["🤖 Claude genera<br/>un prototipo"] --> B["👀 Lo ves<br/>en el editor"]
    B --> C["📌 Marcas un cuadro,<br/>una zona o un tramo"]
    C --> D["💬 Escribes<br/>qué cambiar"]
    D --> E["🛠️ El agente corrige<br/>solo ese tramo"]
    E --> F["🔁 Comparas<br/>antes y ahora"]
    F -->|falta algo| C
    F -->|aprobado| G["📦 Exportas"]
```

## 2. Opinión honesta

**La idea es buena, pero cada pieza ya existe por separado.** Lo que no encontré es un programa que las reúna.

| Pieza | Quién la hace ya |
|---|---|
| Editor en Rust que un agente maneja por MCP | [FilmCraft](https://github.com/storytold/filmcraft), con más de 650 órdenes |
| Editor abierto con agente y grabación de pantalla | [Drift](https://github.com/CutWire-Studios/Drift) |
| Notas sobre un cuadro que un agente corrige | [telestrator](https://github.com/itsloukman/telestrator) y otros proyectos pequeños |
| Varios agentes con tus propias cuentas | [T3 Code](https://github.com/pingdotgg/t3code), [Orca](https://github.com/stablyai/orca), [Herdr](https://github.com/herdrdev/herdr) |

- **Lo que lo haría distinto:** revisión por cuadro + equipo de agentes + grabación + teléfono, pensado para videos hechos con código, como los tuyos.
- **Lo más difícil:** el tamaño. Un editor completo es trabajo de un equipo; FilmCraft tiene decenas de miles de estrellas y cambios diarios. Competir de frente no tiene sentido.
- **Si solo quisieras editar hoy**, FilmCraft o Drift ya sirven. Este proyecto vale la pena por la combinación, por lo que aprendes y como material para tus reels.

## 3. Recomendación

**Construir pequeño lo que nadie reúne y apoyarse en lo que ya existe.**

1. Programa propio con núcleo en **Rust** e interfaz con **Tauri**.
2. Empezar por la **revisión por cuadro** y el servidor **MCP**.
3. **FFmpeg** como programa aparte para cortar, mezclar y exportar. Ya lo tienes instalado.
4. **FilmCraft** como motor externo opcional para edición avanzada, si pasa la prueba en tu equipo.
5. **No** copiar FilmCraft entero para modificarlo: es enorme, cambia cada día y compilarlo en tu equipo no es realista.

> [!NOTE]
> Con Tauri, el núcleo es Rust pero las pantallas se escriben en TypeScript. A cambio, el video se reproduce con el motor de Edge que ya trae Windows y tus escenas WebGL se pueden abrir dentro del editor. Si quieres **100 % Rust**, la opción es egui, con bastante más trabajo.

## 4. Arquitectura

```mermaid
flowchart TB
    subgraph UI["🖥️ Interfaz (Tauri + TypeScript)"]
        R["Revisión por cuadro"]
        L["Línea de tiempo"]
        S["Sesiones de agentes"]
    end
    subgraph N["🦀 Núcleo en Rust"]
        O["Órdenes con autor<br/>y deshacer"]
        P[("proyecto.json<br/>legible")]
        M["Servidor MCP"]
        G["Gestor de agentes"]
    end
    subgraph X["🧩 Módulos opcionales"]
        GR["Grabar pantalla"]
        T["Teléfono ↔ PC"]
    end
    UI --> O
    M --> O
    O --> P
    G --> M
    X --> O
    O --> FF["FFmpeg"]
    O -.-> FC["FilmCraft (opcional)"]
    EXT["Agentes de otras personas"] --> M
```

**Tres reglas:**

- **Una sola puerta.** Interfaz y agentes usan las mismas órdenes. Cada cambio guarda quién lo hizo y se puede deshacer.
- **Los agentes no se pisan.** Cada uno tiene un encargo y sus pistas; las órdenes entran en fila de una en una.
- **Módulos apagados por defecto.** Grabación, teléfono y agentes solo consumen memoria si se usan.

### Qué recibe el agente con cada nota

```json
{
  "id": "nota-07",
  "tramo": { "desde": 10.50, "hasta": 13.62, "cuadro": 630 },
  "zona": { "x": 0.32, "y": 0.61, "ancho": 0.20, "alto": 0.12 },
  "texto": "La moto entra muy rápido, frena antes",
  "imagen": "notas/nota-07.png",
  "estado": "abierta"
}
```

El agente corrige, vuelve a generar **solo ese tramo** y deja la nota como resuelta. Tu exportador actual ya guarda tramos de 2 segundos, así que la idea encaja con cómo trabajas hoy.

## 5. Agentes y cuentas

Se toma **T3 Code** como guía: detectar los programas oficiales ya instalados y usar **su propia sesión**. El editor nunca lee, copia ni guarda contraseñas o claves.

```mermaid
sequenceDiagram
    participant D as Deimer
    participant E as Editor
    participant C as Claude
    participant G as Antigravity (Gemini)
    D->>E: Nota: "aquí falta una imagen de fondo"
    E->>C: Nota + cuadro
    C->>E: Encargo para Gemini
    E->>G: Pide la imagen con tu sesión
    G-->>E: Imagen
    E-->>C: Imagen guardada en el proyecto
    C-->>D: Tramo corregido para revisar
```

| Agente | Conexión | ¿Se puede con tu cuenta? |
|---|---|---|
| **Claude** | Claude Code oficial, o cualquier Claude conectado por MCP | Sí, con el programa oficial sin modificar y tu propio acceso. Una app **no** puede ofrecer un acceso propio a Claude.ai ([condiciones](https://code.claude.com/docs/en/legal-and-compliance)) |
| **Gemini** | Antigravity CLI, con `agy acp` o `agy -p` | Sí. Google permite expresamente ponerle otra interfaz y usarlo como ayudante de otro agente ([condiciones](https://antigravity.google/terms)) |
| **GPT** | Codex CLI | Sí con el acceso del propio Codex, como hace T3 Code. OpenAI tiene además una [vía oficial para apps](https://developers.openai.com/siwc/token-sharing-open-source/codex-app-server) |
| **OpenCode** | `opencode acp` | Usa los proveedores que cada persona ya configuró |

**A tener en cuenta:**

- **Gemini CLI ya no sirve con cuentas personales:** desde el 18-06-2026 Google las pasó a Antigravity.
- En tu equipo no encontré instalados Antigravity, Codex ni OpenCode. Usas Claude desde la app de escritorio.
- Antigravity trae una herramienta que genera imágenes. ⚠️ Falta comprobar con tu cuenta cuántas permite, y si acepta ver videos y oír audios desde el editor.
- Google puede usar lo que envías a Antigravity para mejorar sus productos, salvo que lo desactives en los ajustes.

### Costes

| Uso | Coste |
|---|---|
| Editor, FFmpeg, Rust, Tauri | Gratis |
| Agentes con tus cuentas | Lo que ya pagas; gastan de tus límites |
| Compilar en GitHub Actions | Gratis si el repositorio es **público** |
| API de Gemini: imagen 1K | 0,0336 USD (Nano Banana 3), sin nivel gratuito |
| API de Gemini: video 720p | cerca de 0,07 USD por segundo (Omni 1.2 Flash) |
| API de Gemini: canción | 0,08 USD (Lyria 3.5) |

La API es **opcional** y siempre con tu permiso. [Precios oficiales](https://ai.google.dev/gemini-api/docs/pricing).

## 6. Proyectos de referencia

✅ se puede reutilizar código citando su licencia · 👀 solo inspiración, si el editor va con licencia permisiva

| Proyecto | Hecho en | Licencia | Uso |
|---|---|---|---|
| **FilmCraft** | Rust | MIT / Apache-2.0 | ✅ Motor externo, formato y órdenes MCP |
| **EffectCraft** (tipo After Effects) | Rust | Apache-2.0 | ✅ Animación, más adelante |
| **OpenCut** | TypeScript, pasando a Rust | MIT | ✅ Aún en reescritura, sin aportes externos |
| **T3 Code** ("Tetriscope") | TypeScript | MIT | ✅ Conexión de agentes; no su nombre ni logo |
| **Orca** | TypeScript | MIT | ✅ Agentes en paralelo |
| **Herdr** ("Herder") | Rust | Apache-2.0 | ✅ Terminales y estado de cada agente |
| **telestrator** | JavaScript | MIT | ✅ Notas por cuadro |
| **OpenScreen** | TypeScript | MIT | ✅ Grabación con zoom; archivado |
| **LocalSend** | Dart | Apache-2.0 | ✅ Paso de archivos por wifi |
| **Cap** | Rust | AGPL-3.0; captura y cámara en MIT | ✅ solo `scap-*` y `cap-camera*`; 👀 el resto |
| **Recordly** | TypeScript | AGPL-3.0 | 👀 |
| **Drift** | C++ / Qt | GPL-3.0 | 👀 |
| **Kdenlive, Shotcut, Friction** | C++ | GPL-3.0 | 👀 |
| **Olive** | C++ | GPL-3.0 | 👀 Sin cambios desde 2024 |
| **OBS, Natron** | C / C++ | GPL-2.0 | 👀 |
| **MLT** | C | LGPL-2.1 | Como librería, no copiando su código |

After Effects no es abierto: sirve solo para mirar funciones.

## 7. Opciones técnicas

| Parte | Elegida | Alternativas y por qué no ahora |
|---|---|---|
| **Interfaz** | Tauri 2 | **egui:** todo en Rust, pero hay que construir el reproductor. **Slint:** licencia GPL, gratuita con condiciones o de pago. **GPUI:** aún en 0.3. **Iced:** aún en 0.14 y sin versión nueva en 2026 |
| **Video** | FFmpeg como programa aparte | **GStreamer:** otra instalación grande. **Enlazar FFmpeg:** compilar en Windows se complica |
| **Composición** | Ninguna al principio: ves el MP4 real | **wgpu** cuando haya efectos en vivo |
| **Audio** | FFmpeg | **cpal** al grabar micrófono |
| **Grabar pantalla** | `windows-capture` (MIT) | **OBS** es GPL y mucho más grande |
| **MCP** | `rmcp`, la librería oficial | — |
| **Agentes** | `agent-client-protocol` + terminal | Manejar el navegador: lento y frágil |
| **Teléfono** | Página local con código QR | App propia: mucho trabajo. LocalSend: después |

### Teléfono ↔ PC

Escaneas un QR y se abre una página en el navegador del teléfono: **subir** videos al proyecto o **bajar** los del PC. Va por tu wifi, sin nube ni app, con un código que caduca. El video queda guardado en el proyecto al terminar.

### Cómo trabajar con un equipo modesto

Celeron N4500, 8 GB de RAM y gráfica Intel UHD:

- GitHub Actions hace las compilaciones completas; en tu equipo solo comprobaciones rápidas.
- Pocas librerías y partes pequeñas, para recompilar solo lo que cambia.
- Vista previa en baja resolución; la calidad completa, al exportar.
- **Una tarea pesada a la vez**, con cola: exportar, grabar o generar.
- Varios agentes a la vez gastan memoria. Empezaremos con **dos** y mediremos.

## 8. Etapas

Cada etapa termina en algo que puedes usar, y no se pasa a la siguiente sin tu visto bueno.

```mermaid
flowchart LR
    E0["0 · Pruebas"] --> E1["1 · Revisión<br/>por cuadro"]
    E1 --> E2["2 · Agentes"]
    E2 --> E3["3 · Teléfono"]
    E3 --> E4["4 · Montaje"]
    E4 --> E5["5 · Grabación"]
    style E1 fill:#2563eb,color:#fff
```

| Etapa | Qué podrás hacer | Terminada cuando |
|---|---|---|
| **0 · Pruebas** | Saber si las piezas funcionan en tu equipo | Un reel tuyo se ve fluido, sabemos si FilmCraft abre y cuánta memoria gasta cada cosa |
| **1 · Revisión** ⭐ | Marcar cuadro, zona o tramo; Claude lee la nota y corrige; comparar antes y ahora | Corriges un reel real sin explicar segundos en el chat |
| **2 · Agentes** | Sesiones dentro del editor; Claude encarga imágenes a Gemini | Una imagen pedida por Claude llega sola al proyecto |
| **3 · Teléfono** | Pasar videos en los dos sentidos con un QR | Un video va y vuelve sin cable |
| **4 · Montaje** | Cortar, ordenar, música, textos y exportar | Montas un reel completo dentro del editor |
| **5 · Grabación** | Grabar pantalla, con zoom en los clics | Grabas una demo y queda en la línea de tiempo |

**Primera versión útil: etapa 1.** No hay fechas hasta medir en la etapa 0.

> [!WARNING]
> FilmCraft se cerraba al abrir en gráficas Intel UHD con un controlador casi igual al tuyo. El [aviso](https://github.com/storytold/filmcraft/issues/512) consta como resuelto, pero hay que probarlo en tu equipo.

## 9. Decisiones de Deimer

| # | Decisión | Recomendación |
|---|---|---|
| 1 | ¿Tauri (Rust + TypeScript) o 100 % Rust? | Tauri |
| 2 | Nombre provisional | **Claqueta**. Otros: Retoque, Fotograma |
| 3 | ¿Repositorio público o privado? | Público: compilación gratis y sirve de portafolio |
| 4 | Licencia | MIT o Apache-2.0, a elección de quien lo use |
| 5 | ¿Permiso para las descargas de la etapa 0? | Sí, de una en una |

**Nombres:** al 29-12-2026 los tres están libres como paquete de Rust. Existen repositorios pequeños llamados igual; ⚠️ no revisé marcas registradas.

**Descarga para empezar la etapa 0:** FilmCraft 0.21.1 portátil para Windows, 123 MB, desde [su página de GitHub](https://github.com/storytold/filmcraft/releases/tag/v0.21.1). Rust, las herramientas de compilación de Microsoft y Antigravity vendrían después; de cada una diré origen y tamaño antes de pedir permiso.

## 10. Fuentes principales

- **Editores:** [FilmCraft](https://github.com/storytold/filmcraft) · [guía para agentes](https://github.com/storytold/filmcraft/blob/main/docs/agents.md) · [OpenCut](https://github.com/OpenCut-app/OpenCut) · [Drift](https://github.com/CutWire-Studios/Drift) · [Kdenlive](https://github.com/KDE/kdenlive) · [Shotcut](https://github.com/mltframework/shotcut) · [Olive](https://github.com/olive-editor/olive) · [Friction](https://github.com/friction2d/friction) · [Natron](https://github.com/NatronGitHub/Natron)
- **Grabadores:** [Recordly](https://github.com/webadderallorg/Recordly) · [licencia de Cap](https://github.com/CapSoftware/Cap/blob/main/LICENSE) · [OpenScreen](https://github.com/siddharthvaddem/openscreen) · [OBS](https://github.com/obsproject/obs-studio)
- **Agentes:** [cómo conecta T3 Code](https://github.com/pingdotgg/t3code/blob/main/docs/internals/03_providers.md) · [agentes con ACP](https://agentclientprotocol.com/get-started/agents) · [Antigravity sin ventana](https://antigravity.google/docs/cli/headless/) · [Antigravity por ACP](https://antigravity.google/docs/ide/extensions/acp/) · [aviso de Gemini CLI](https://github.com/google-gemini/gemini-cli)
- **Librerías:** [rmcp](https://docs.rs/crate/rmcp) · [agent-client-protocol](https://docs.rs/crate/agent-client-protocol) · [windows-capture](https://docs.rs/crate/windows-capture) · [Tauri](https://v2.tauri.app/start/prerequisites/) · [Slint](https://docs.rs/crate/slint)
- **Otros:** [protocolo de LocalSend](https://github.com/localsend/protocol) · [facturación de GitHub Actions](https://docs.github.com/en/billing/concepts/product-billing/github-actions)
