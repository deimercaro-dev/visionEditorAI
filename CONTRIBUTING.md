# 🤝 Cómo se trabaja en este proyecto

## Ramas

`develop` es la rama por defecto. Cada funcionalidad va en su propia rama y vuelve a `develop` con una propuesta de cambios (*pull request*).

```mermaid
gitGraph
    commit id: "🎉 inicio"
    branch develop
    checkout develop
    branch feature/notas-por-cuadro
    commit id: "✨ feat: marcar zona"
    commit id: "✅ test: zona"
    checkout develop
    merge feature/notas-por-cuadro
    checkout main
    merge develop tag: "v0.1.0"
```

| Rama | Para qué |
|---|---|
| `develop` | Trabajo al día. Rama por defecto |
| `main` | Solo versiones publicadas. Se crea con la primera |
| `feature/…` | Una funcionalidad |
| `fix/…` | Una corrección |
| `docs/…` | Documentación |

## Commits

Formato: `emoji tipo(parte): qué cambia`, en español y en presente.

```text
✨ feat(notas): permite marcar una zona del cuadro
```

| Emoji | Tipo | Uso |
|:-:|---|---|
| 🎉 | `chore` | Solo el primer commit |
| ✨ | `feat` | Función nueva |
| 🐛 | `fix` | Corrección |
| 📝 | `docs` | Documentación |
| 📄 | `docs` | Licencias |
| 🔀 | `merge` | Unir una rama a `develop` |
| ♻️ | `refactor` | Reordenar código sin cambiar lo que hace |
| ⚡ | `perf` | Más rápido o menos memoria |
| ✅ | `test` | Pruebas |
| 💄 | `style` | Aspecto de la interfaz |
| 👷 | `ci` | GitHub Actions |
| 📦 | `build` | Dependencias y compilación |
| 🔧 | `chore` | Configuración y tareas |

Un commit, una idea. Si el título necesita una "y", probablemente son dos.

## Compilar

Hace falta Node 22.13 o posterior y, para el programa, Rust con las herramientas de C++ de Microsoft. La interfaz no usa paquetes de npm.

| Quiero | Orden |
|---|---|
| Ver la interfaz en el navegador, sin Rust | `node herramientas/demostracion.mjs video.mp4 corregido.mp4` |
| Preparar la interfaz | `node herramientas/construir.mjs` |
| Pasar las pruebas | `cargo test --workspace` |
| Compilar todo | `cargo build --release --workspace` |

Prepara la interfaz antes de compilar: va dentro del programa. Si tu equipo es modesto, sube la rama, abre la propuesta y GitHub lo compila por ti.

## Antes de unir a `develop`

- [ ] Compila y pasan las pruebas en GitHub Actions
- [ ] La documentación refleja el cambio
- [ ] El código de terceros conserva su licencia y su cita
- [ ] No hay claves, correos ni datos personales

## Código de otros proyectos

Se puede reutilizar código **MIT, Apache-2.0 o similar**, citando su origen. El de proyectos **GPL o AGPL** (Drift, Kdenlive, Shotcut, Recordly, OBS) no se copia ni se traduce a Rust: solo se miran sus funciones.
