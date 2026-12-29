// Dibuja el icono: un cuadro de video con una zona señalada. Uso: node herramientas/icono.mjs
import { writeFileSync } from 'node:fs';
import { deflateSync, crc32 } from 'node:zlib';

const FONDO = [24, 26, 31], NOTA = [255, 197, 61], CLARO = [236, 238, 242];
const redondo = (x, y, x1, y1, x2, y2, r) => {
  const dx = Math.max(x1 + r - x, x - (x2 - r), 0), dy = Math.max(y1 + r - y, y - (y2 - r), 0);
  return x >= x1 && x <= x2 && y >= y1 && y <= y2 && Math.hypot(dx, dy) <= r;
};
function color(x, y) {
  if (!redondo(x, y, 0.02, 0.02, 0.98, 0.98, 0.2)) return null;
  if (redondo(x, y, 0.5, 0.5, 0.86, 0.86, 0.06)) return redondo(x, y, 0.58, 0.58, 0.78, 0.78, 0.02) ? FONDO : NOTA;
  // Triángulo de reproducir.
  if (x >= 0.2 && x <= 0.62 && Math.abs(y - 0.4) <= 0.25 * (1 - (x - 0.2) / 0.42)) return CLARO;
  return FONDO;
}
/** RGBA con 4×4 muestras por punto para suavizar los bordes. */
function dibujar(n) {
  const datos = Buffer.alloc(n * n * 4);
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const s = [0, 0, 0, 0];
    for (let i = 0; i < 16; i++) {
      const c = color((x + (i % 4 + 0.5) / 4) / n, (y + (Math.floor(i / 4) + 0.5) / 4) / n);
      if (c) { s[0] += c[0]; s[1] += c[1]; s[2] += c[2]; s[3] += 1; }
    }
    if (s[3]) datos.set([s[0] / s[3], s[1] / s[3], s[2] / s[3], s[3] * 255 / 16].map(Math.round), (y * n + x) * 4);
  }
  return datos;
}
function png(n) {
  const parte = (tipo, d) => {
    const cuerpo = Buffer.concat([Buffer.from(tipo), d]), v = Buffer.alloc(cuerpo.length + 8);
    v.writeUInt32BE(d.length); cuerpo.copy(v, 4); v.writeUInt32BE(crc32(cuerpo), cuerpo.length + 4);
    return v;
  };
  const cabeza = Buffer.alloc(13);
  cabeza.writeUInt32BE(n); cabeza.writeUInt32BE(n, 4); cabeza.set([8, 6, 0, 0, 0], 8);
  const puntos = dibujar(n), filas = Buffer.alloc(n * (n * 4 + 1));
  for (let y = 0; y < n; y++) puntos.copy(filas, y * (n * 4 + 1) + 1, y * n * 4, (y + 1) * n * 4);
  return Buffer.concat([Buffer.from('\x89PNG\r\n\x1a\n', 'latin1'), parte('IHDR', cabeza), parte('IDAT', deflateSync(filas)), parte('IEND', Buffer.alloc(0))]);
}
/** Los tamaños pequeños van en BMP: es lo que mejor entiende Windows. */
function bmp(n) {
  const cabeza = Buffer.alloc(40), puntos = dibujar(n), datos = Buffer.alloc(n * n * 4);
  cabeza.writeUInt32LE(40); cabeza.writeInt32LE(n, 4); cabeza.writeInt32LE(n * 2, 8);
  cabeza.writeUInt16LE(1, 12); cabeza.writeUInt16LE(32, 14);
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const o = (y * n + x) * 4;
    datos.set([puntos[o + 2], puntos[o + 1], puntos[o], puntos[o + 3]], ((n - 1 - y) * n + x) * 4);
  }
  return Buffer.concat([cabeza, datos, Buffer.alloc(Math.ceil(n / 32) * 4 * n)]);
}
const tamanos = [16, 32, 48, 256];
const imagenes = tamanos.map((n) => (n === 256 ? png(n) : bmp(n)));
const indice = Buffer.alloc(6 + 16 * tamanos.length);
indice.writeUInt16LE(1, 2); indice.writeUInt16LE(tamanos.length, 4);
let lugar = indice.length;
imagenes.forEach((d, i) => {
  const o = 6 + 16 * i, n = tamanos[i] % 256;
  indice.set([n, n, 0, 0], o); indice.writeUInt16LE(1, o + 4); indice.writeUInt16LE(32, o + 6);
  indice.writeUInt32LE(d.length, o + 8); indice.writeUInt32LE(lugar, o + 12);
  lugar += d.length;
});
const carpeta = new URL('../app/icons/', import.meta.url);
writeFileSync(new URL('icon.png', carpeta), png(256));
writeFileSync(new URL('icon.ico', carpeta), Buffer.concat([indice, ...imagenes]));
