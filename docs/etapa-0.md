# 🧪 Etapa 0: pruebas en el equipo

> Medido el 29-12-2026 en un Celeron N4500, 8 GB de RAM y gráfica Intel UHD (controlador 31.0.101.2125), Windows 11.
> Había otros programas abiertos y quedaban entre 1,4 y 1,9 GB de memoria libre, así que los tiempos son orientativos. Una medida por prueba.
> El video de prueba es un patrón generado con FFmpeg: 1080×1920, 60 cuadros por segundo, 3 segundos. **No es un reel real.**

## Resumen

| Pregunta | Resultado |
|---|---|
| ¿FilmCraft abre aquí? | ✅ Sí. Detecta el fallo de Intel y usa DirectX 12 |
| ¿Sirve por MCP, sin ventana? | ✅ Sí. Ofrece 17 herramientas |
| ¿Guarda notas con autor y tramo? | ✅ Sí, dentro del proyecto. No guarda una zona del cuadro |
| ¿Sirve para exportar aquí? | ❌ Lento: usa el procesador |
| ¿El motor de Edge muestra el cuadro exacto? | ✅ Sí, en los 4 saltos probados |
| ¿Reproduce fluido a 60 cuadros? | ⚠️ Casi: perdió 28 cuadros en 8 segundos |

## FilmCraft 0.21.1

| Medida | Valor |
|---|---|
| Descarga | 123 MB, suma SHA-256 correcta y firma digital válida |
| Aparece la ventana | 16 s |
| Responde con normalidad | entre 24 y 32 s |
| Memoria, sin proyecto | 395 MB |

## FilmCraft y FFmpeg con el mismo trabajo

| Tarea | FilmCraft | FFmpeg |
|---|--:|--:|
| Guardar un cuadro como imagen | 7,4 s | 1,8 s |
| Exportar 1 s de video a 540×960 | 19,8 s | 4,4 s |

```mermaid
xychart-beta
    title "Exportar 1 segundo a 540x960 (segundos, menos es mejor)"
    x-axis ["FilmCraft", "FFmpeg"]
    y-axis "Segundos" 0 --> 20
    bar [19.8, 4.4]
```

## Reproducción con el motor de Edge

Es el mismo motor que usa Tauri en Windows, y ya está instalado.

| Salto pedido | Cuadro mostrado | Tardó |
|--:|--:|--:|
| 0,50 s | 0,50 s | 84 ms |
| 1,50 s | 1,50 s | 220 ms |
| 2,25 s | 2,25 s | 380 ms |
| 1,00 s | 1,00 s | 194 ms |

## Conclusiones

1. **Tauri y FFmpeg se confirman** como base de la primera versión.
2. **FilmCraft queda como opción**, no como pieza necesaria. En este equipo no conviene para exportar.
3. **Las notas serán propias**, porque necesitamos marcar una zona dentro del cuadro.
4. **Vista previa ligera:** convendrá una copia reducida para ver el video sin tirones.

## Pendiente

- [ ] Repetir la reproducción con un reel real
- [ ] Probar Antigravity con la cuenta de Deimer: imágenes, video y audio
