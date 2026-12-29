import type { Version, Zona } from './tipos.js';
import { servicio } from './servicio.js';
import { buscar, limitar } from './util.js';

/** Solo para formatos que no dicen cuántos cuadros por segundo tienen. */
const FPS_SUPUESTO = 30;
const LADO_MAXIMO_IMAGEN = 1280;
/** Mientras se reproduce, los mandos se refrescan unas 15 veces por segundo y dejan sitio al video. */
const REFRESCO_MS = 66;

const escenario = buscar('escenario');
const video = buscar<HTMLVideoElement>('video');
const cuadro = buscar('cuadro');
const videoAntes = buscar<HTMLVideoElement>('video-antes');
const cuadroAntes = buscar('cuadro-antes');

let version: Version | null = null;
let antes: Version | null = null;
let alCambiar = (): void => {};

const fps = (): number => version?.medidas?.fps ?? FPS_SUPUESTO;
const duracion = (): number => version?.medidas?.duracion ?? (Number.isFinite(video.duration) ? video.duration : 0);
const numeroCuadro = (): number => Math.floor(video.currentTime * fps() + 0.01);
const ultimoCuadro = (): number => Math.max(0, Math.round(duracion() * fps()) - 1);

/** Apunta a mitad del cuadro: justo en el borde, el redondeo podría enseñar el anterior. */
function irACuadro(n: number): void {
  const t = (limitar(n, 0, ultimoCuadro()) + 0.5) / fps();
  video.currentTime = t;
  if (antes) videoAntes.currentTime = t;
}

function ajustar(): void {
  const { width, height } = escenario.getBoundingClientRect();
  const mostrados: [HTMLElement, HTMLVideoElement][] = antes
    ? [[cuadroAntes, videoAntes], [cuadro, video]]
    : [[cuadro, video]];
  const ancho = (width - 28 - 14 * (mostrados.length - 1)) / mostrados.length;
  const alto = height - 28;
  for (const [caja, v] of mostrados) {
    if (!v.videoWidth) continue;
    const escala = Math.min(ancho / v.videoWidth, alto / v.videoHeight);
    caja.style.width = `${Math.floor(v.videoWidth * escala)}px`;
    caja.style.height = `${Math.floor(v.videoHeight * escala)}px`;
  }
}

function esperar(v: HTMLVideoElement, evento: string): Promise<void> {
  return new Promise((bien, mal) => {
    const limpiar = (): void => {
      v.removeEventListener(evento, exito);
      v.removeEventListener('error', fallo);
    };
    const exito = (): void => { limpiar(); bien(); };
    const fallo = (): void => { limpiar(); mal(new Error('No se puede reproducir este video. ¿Se movió o usa otro formato?')); };
    v.addEventListener(evento, exito);
    v.addEventListener('error', fallo);
  });
}

async function cargar(v: HTMLVideoElement, de: Version, t: number): Promise<void> {
  const lista = esperar(v, 'loadeddata');
  v.src = servicio.urlVideo(de.ruta);
  await lista;
  v.currentTime = limitar(t, 0, Math.max(0, v.duration - 0.001));
}

export const reproductor = {
  get version() { return version; },
  get antes() { return antes; },
  get parado() { return video.paused; },
  get duracion() { return duracion(); },
  get cuadro() { return numeroCuadro(); },
  get ultimoCuadro() { return ultimoCuadro(); },
  /** Momento en que empieza el cuadro que se ve. */
  get segundo() { return numeroCuadro() / fps(); },

  alCambiar(f: () => void): void { alCambiar = f; },
  irACuadro,
  irASegundo(t: number): void { irACuadro(Math.floor(t * fps() + 0.01)); },
  mover(n: number): void { video.pause(); irACuadro(numeroCuadro() + n); },
  parar(): void { video.pause(); },
  alternar(): void {
    if (!video.paused) return video.pause();
    if (numeroCuadro() >= ultimoCuadro()) irACuadro(0);
    void video.play();
  },
  velocidad(v: number): void { video.playbackRate = videoAntes.playbackRate = v; },

  async abrir(nueva: Version): Promise<void> {
    const t = version ? video.currentTime : 0;
    video.pause();
    version = nueva;
    cuadro.hidden = false;
    await cargar(video, nueva, t);
    ajustar();
    alCambiar();
  },

  async comparar(con: Version | null): Promise<void> {
    video.pause();
    antes = con;
    cuadroAntes.hidden = !con;
    if (con) {
      await cargar(videoAntes, con, video.currentTime);
      videoAntes.muted = true;
    } else {
      videoAntes.removeAttribute('src');
      videoAntes.load();
    }
    ajustar();
    alCambiar();
  },

  /** El cuadro que se ve, en JPEG y base64, con la zona recuadrada. */
  async capturar(zona: Zona | null): Promise<string> {
    if (video.seeking) await esperar(video, 'seeked');
    const escala = Math.min(1, LADO_MAXIMO_IMAGEN / Math.max(video.videoWidth, video.videoHeight));
    const lienzo = document.createElement('canvas');
    lienzo.width = Math.round(video.videoWidth * escala);
    lienzo.height = Math.round(video.videoHeight * escala);
    const c = lienzo.getContext('2d');
    if (!c) throw new Error('No se pudo copiar el cuadro.');
    c.drawImage(video, 0, 0, lienzo.width, lienzo.height);
    if (zona) {
      const r = [zona.x * lienzo.width, zona.y * lienzo.height, zona.ancho * lienzo.width, zona.alto * lienzo.height] as const;
      c.lineWidth = 7;
      c.strokeStyle = '#000';
      c.strokeRect(...r);
      c.lineWidth = 4;
      c.strokeStyle = '#ffc53d';
      c.strokeRect(...r);
    }
    return lienzo.toDataURL('image/jpeg', 0.85).split(',')[1] ?? '';
  },
};

new ResizeObserver(ajustar).observe(escenario);
for (const e of ['play', 'pause', 'seeked', 'ended']) video.addEventListener(e, () => alCambiar());
video.addEventListener('play', () => { if (antes) void videoAntes.play(); });
video.addEventListener('pause', () => {
  if (!antes) return;
  videoAntes.pause();
  videoAntes.currentTime = video.currentTime;
});
let refrescado = 0;
const alPintar = (ahora: number): void => {
  if (!video.paused && ahora - refrescado >= REFRESCO_MS) {
    refrescado = ahora;
    alCambiar();
  }
  video.requestVideoFrameCallback(alPintar);
};
video.requestVideoFrameCallback(alPintar);
