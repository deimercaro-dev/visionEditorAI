# 📌 Revisión por cuadro

Señalas lo que no te gusta en el propio video y un agente lo corrige, sin explicar segundos en un chat.

```mermaid
sequenceDiagram
    actor P as Tú
    participant E as visionEditorAI
    participant A as Agente (Claude)
    P->>E: Señalas una zona y escribes la nota
    A->>E: listar_notas y ver_nota
    E-->>A: Texto, tramo e imagen del cuadro
    A->>A: Cambia solo eso y exporta otro video
    A->>E: agregar_version y resolver_nota
    E-->>P: Aviso: hay una versión nueva
    P->>E: Comparas antes y ahora
```

## Dejar una nota

| Quieres señalar | Cómo |
|---|---|
| Una zona | Arrastra sobre la imagen |
| Un cuadro | `C`, o el botón **Comentar** |
| Un tramo | `I` al empezar, `O` al terminar y luego `C` |

Escribe y pulsa `Intro`. Con `Mayús` + `Intro` haces otra línea y con `Esc` cancelas.

| Tecla | Acción |
|---|---|
| `Espacio` | Reproducir o parar |
| `←` `→` | Un cuadro |
| `Mayús` + `←` `→` | Diez cuadros |

## Conectar a Claude

1. Pulsa **Conectar agente** y copia el mensaje.
2. Pégalo en Claude Code. Solo hace falta una vez.
3. En una sesión nueva, pídele: «Atiende mis notas de visionEditorAI».

El agente trabaja con su propia sesión. El editor no ve tu cuenta ni guarda contraseñas.

> [!NOTE]
> El editor no cambia el video por su cuenta. El agente necesita poder rehacerlo, por ejemplo con el código o el proyecto del que salió.

## Herramientas para agentes

`vision-mcp.exe` es un servidor MCP. Sirve para cualquier agente que admita MCP por entrada y salida estándar.

| Herramienta | Qué hace |
|---|---|
| `ver_proyecto` | Versiones del video, medidas y notas que esperan |
| `listar_notas` | Notas pendientes, en orden |
| `ver_nota` | Una nota con la imagen del cuadro y la zona recuadrada |
| `tomar_nota` | Avisa de que empieza, para que otro agente no la repita |
| `responder_nota` | Pregunta o comenta sin cerrar la nota |
| `agregar_version` | Añade el video corregido |
| `resolver_nota` | Cierra la nota e indica en qué versión se ve |

| Opción | Uso |
|---|---|
| `--autor <nombre>` | Firma del agente |
| `--proyecto <carpeta>` | Un proyecto concreto. Sin ella, el que esté abierto en el editor |

## Qué se guarda

Tu video no se toca. Junto a él se crea una carpeta que puedes abrir y leer:

```text
reel.mp4
reel.visioneditor/
├── proyecto.json   Notas, conversaciones y versiones
└── notas/1.jpg     Cuadro de cada nota, con la zona señalada
```

- La carpeta guarda la ruta completa de los videos: si los mueves, el proyecto no los encuentra.
- El último proyecto abierto se apunta en `~/.visioneditorai/activo.json`.

## Medido en un equipo modesto

Celeron N4500 con 8 GB de RAM y un video de prueba de 1080×1920 a 60 cuadros por segundo. Pocas repeticiones: son valores orientativos.

| Medida | Valor |
|---|---|
| Tamaño del programa y del servidor MCP | 5,7 MB |
| Abrir la ventana con el video listo | de 3 a 4 s |
| Reproducir | 176 de 180 cuadros, con 1 a 5 perdidos |
| Memoria con dos videos en comparación | de 560 a 600 MB |

La primera reproducción tarda unos 2 segundos en arrancar.

## Límites actuales

- Formatos: MP4, MOV, M4V y WebM, siempre que Windows sepa reproducirlos.
- En WebM se suponen 30 cuadros por segundo, porque el archivo no siempre lo dice.
- En videos con velocidad variable, como los de algunos teléfonos, el número de cuadro es aproximado.
