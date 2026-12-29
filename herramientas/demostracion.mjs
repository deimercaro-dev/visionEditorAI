// Abre la interfaz en un navegador, sin compilar Rust, con un proyecto de mentira en memoria.
// Uso: node herramientas/demostracion.mjs video.mp4 [video-corregido.mp4]
import { execFileSync } from 'node:child_process';
import { createReadStream, existsSync, statSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { basename, extname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import './construir.mjs';

const videos = process.argv.slice(2).map((v) => resolve(v));
if (!videos.length || !videos.every(existsSync)) {
  console.error('Indica un video que exista: node herramientas/demostracion.mjs video.mp4 [video-corregido.mp4]');
  process.exit(1);
}
const dist = fileURLToPath(new URL('../interfaz/dist/', import.meta.url));
/** Con ffprobe se usan las medidas reales; sin él, la interfaz supone 30 cuadros por segundo. */
function medir(video) {
  try {
    const salida = execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=width,height,avg_frame_rate,duration', '-of', 'json', video]);
    const s = JSON.parse(salida).streams[0];
    const [n, d] = s.avg_frame_rate.split('/').map(Number);
    return { fps: n / d, duracion: Number(s.duration), ancho: s.width, alto: s.height };
  } catch {
    return null;
  }
}
const medidas = videos.map(medir);
const TIPOS = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css' };

// Se ejecuta en el navegador y hace de programa. `agente` imita lo que haría Claude.
function programaDeMentira(medidas, nombre) {
  const p = { revision: 0, nombre, versiones: [], notas: [] };
  const version = (i, autor, resumen) => p.versiones.push({ numero: i + 1, ruta: String(i), autor, resumen, fecha: 0, medidas: medidas[i] });
  version(0, 'Tú', 'Primera versión');
  const vista = () => structuredClone({ carpeta: 'demo', proyecto: p });
  const nota = (id) => p.notas.find((n) => n.id === id);
  const cambio = (f) => (args) => { f(args); p.revision += 1; return vista(); };
  let siguiente = 1;
  const ordenes = {
    al_iniciar: vista,
    leer: ({ revision }) => (revision === p.revision ? null : vista()),
    crear_nota: cambio(({ nota: n, imagen }) => {
      window.ultimaImagen = imagen;
      p.notas.push({ ...n, id: siguiente++, cuadro: Math.floor(n.desde * (medidas[0]?.fps ?? 30) + 0.01), autor: 'Tú', estado: 'abierta', mensajes: [], resuelta_en: null, fecha: 0 });
    }),
    responder_nota: cambio(({ id, mensaje }) => nota(id).mensajes.push({ autor: 'Tú', texto: mensaje, fecha: 0 })),
    descartar_nota: cambio(({ id }) => { nota(id).estado = 'descartada'; }),
    reabrir_nota: cambio(({ id }) => Object.assign(nota(id), { estado: 'abierta', resuelta_en: null })),
    borrar_nota: cambio(({ id }) => { p.notas = p.notas.filter((n) => n.id !== id); }),
    ruta_servidor: () => 'C:\\visionEditorAI\\vision-mcp.exe',
  };
  window.agente = {
    tomar: cambio((id) => { nota(id).estado = 'en_curso'; }),
    resolver: cambio((id) => {
      if (p.versiones.length < medidas.length) version(p.versiones.length, 'Claude', 'Corregido');
      Object.assign(nota(id), { estado: 'resuelta', resuelta_en: p.versiones.length });
      nota(id).mensajes.push({ autor: 'Claude', texto: 'Listo, ya está corregido.', fecha: 0 });
    }),
  };
  window.__TAURI__ = {
    core: {
      convertFileSrc: (i) => `/video/${i}`,
      invoke: async (orden, args = {}) => {
        if (!ordenes[orden]) throw `«${orden}» no está en la demostración.`;
        return ordenes[orden](args);
      },
    },
  };
}

const servidor = createServer(async (pedido, respuesta) => {
  const ruta = new URL(pedido.url, 'http://x').pathname;
  const video = videos[Number(/^\/video\/(\d+)$/.exec(ruta)?.[1] ?? -1)];
  if (video) {
    const total = statSync(video).size;
    const rango = /^bytes=(\d+)-(\d*)$/.exec(pedido.headers.range ?? '');
    const inicio = rango ? Number(rango[1]) : 0;
    const fin = rango?.[2] ? Math.min(Number(rango[2]), total - 1) : total - 1;
    respuesta.writeHead(rango ? 206 : 200, {
      'Content-Type': 'video/mp4',
      'Accept-Ranges': 'bytes',
      'Content-Length': fin - inicio + 1,
      ...(rango && { 'Content-Range': `bytes ${inicio}-${fin}/${total}` }),
    });
    createReadStream(video, { start: inicio, end: fin }).on('error', () => respuesta.destroy()).pipe(respuesta);
    return;
  }
  const archivo = ruta === '/' ? 'index.html' : basename(ruta);
  try {
    let datos = await readFile(dist + archivo, 'utf8');
    if (archivo === 'index.html') {
      const datosDemo = `${JSON.stringify(medidas)}, ${JSON.stringify(basename(videos[0], extname(videos[0])))}`;
      datos = datos.replace('<script type="module"', () => `<script>(${programaDeMentira})(${datosDemo})</script>\n    <script type="module"`);
    }
    respuesta.writeHead(200, { 'Content-Type': `${TIPOS[extname(archivo)] ?? 'text/plain'}; charset=utf-8` }).end(datos);
  } catch {
    respuesta.writeHead(404).end();
  }
});
servidor.listen(Number(process.env.PORT ?? 4173), '127.0.0.1', () =>
  console.log(`Abre http://127.0.0.1:${servidor.address().port}`));
