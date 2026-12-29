import type { NuevaNota, Zona } from './tipos.js';
import { reproductor } from './reproductor.js';
import { buscar, crear, hora, intentar, limitar } from './util.js';

const escenario = buscar('escenario');
const marcas = buscar('marcas');
const formulario = buscar<HTMLFormElement>('redactor');
const donde = buscar('redactor-donde');
const texto = buscar<HTMLTextAreaElement>('redactor-texto');
const pistaTramo = buscar('pista-tramo');

/** Por debajo de esto es un clic, no un recuadro. */
const ARRASTRE_MINIMO = 6;

type Guardar = (nota: NuevaNota, imagen: string) => Promise<boolean>;
type Borrador = Omit<NuevaNota, 'texto'> & { imagen: string };

let guardar: Guardar = async () => false;
let borrador: Borrador | null = null;
let guardando = false;
let desde: number | null = null;
let hasta: number | null = null;

export function dibujarZona(zona: Zona, rotulo = '', clase = ''): HTMLElement {
  const e = crear('div', { className: `zona ${clase} ${zona.y < 0.05 ? 'arriba' : ''}` });
  if (rotulo) e.append(crear('span', { textContent: rotulo }));
  Object.assign(e.style, {
    left: `${zona.x * 100}%`, top: `${zona.y * 100}%`, width: `${zona.ancho * 100}%`, height: `${zona.alto * 100}%`,
  });
  return e;
}

function pintarTramo(): void {
  const total = reproductor.duracion;
  pistaTramo.hidden = desde === null || !total;
  if (desde === null || !total) return;
  pistaTramo.style.left = `${(desde / total) * 100}%`;
  pistaTramo.style.width = `${(((hasta ?? desde) - desde) / total) * 100}%`;
}

function colocar(zona: Zona | null): void {
  const caja = marcas.getBoundingClientRect();
  const fuera = escenario.getBoundingClientRect();
  const derecha = caja.left - fuera.left + (zona ? (zona.x + zona.ancho) * caja.width : caja.width);
  const izquierda = caja.left - fuera.left + (zona ? zona.x * caja.width : 0);
  const { offsetWidth: ancho, offsetHeight: alto } = formulario;
  const x = derecha + 12 + ancho <= fuera.width ? derecha + 12 : izquierda - ancho - 12;
  const y = caja.top - fuera.top + (zona ? zona.y * caja.height : caja.height / 3);
  formulario.style.left = `${limitar(x, 8, fuera.width - ancho - 8)}px`;
  formulario.style.top = `${limitar(y, 8, fuera.height - alto - 8)}px`;
}

export const marcado = {
  alGuardar(f: Guardar): void { guardar = f; },
  get abierto() { return borrador !== null; },

  empezarTramo(): void {
    desde = reproductor.segundo;
    if (hasta !== null && hasta <= desde) hasta = null;
    pintarTramo();
  },
  terminarTramo(): void {
    const t = reproductor.segundo;
    desde ??= 0;
    if (t <= desde) desde = 0;
    hasta = t > 0 ? t : null;
    pintarTramo();
  },
  quitarTramo(): void {
    desde = hasta = null;
    pintarTramo();
  },

  async comentar(zona: Zona | null): Promise<void> {
    const version = reproductor.version;
    if (!version) return;
    marcado.cerrar();
    reproductor.parar();
    const tramo = desde !== null && hasta !== null;
    // Con recuadro, la imagen es la del cuadro donde se dibujó.
    if (tramo && !zona) reproductor.irASegundo(desde ?? 0);
    const imagen = await intentar(() => reproductor.capturar(zona));
    if (imagen === null) return;
    const inicio = tramo ? (desde ?? 0) : reproductor.segundo;
    borrador = { version: version.numero, desde: inicio, hasta: tramo ? hasta : null, zona, imagen };
    donde.textContent = tramo ? `De ${hora(inicio)} a ${hora(hasta ?? 0)}` : `En ${hora(inicio)}, cuadro ${reproductor.cuadro}`;
    if (zona) marcas.append(dibujarZona(zona, '', 'nueva borrador'));
    formulario.hidden = false;
    colocar(zona);
    texto.focus();
  },

  cerrar(): void {
    borrador = null;
    formulario.hidden = true;
    texto.value = '';
    marcas.querySelector('.borrador')?.remove();
  },
};

async function enviar(): Promise<void> {
  if (!borrador || guardando) return;
  if (!texto.value.trim()) return texto.focus();
  const { imagen, ...nota } = borrador;
  guardando = true;
  // Si falla, el texto sigue ahí para reintentar.
  if (await guardar({ ...nota, texto: texto.value }, imagen)) {
    marcado.cerrar();
    marcado.quitarTramo();
  }
  guardando = false;
}

formulario.addEventListener('submit', (e) => { e.preventDefault(); void enviar(); });
buscar('redactor-cancelar').addEventListener('click', () => marcado.cerrar());
texto.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') marcado.cerrar();
  if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
    e.preventDefault();
    void enviar();
  }
});

marcas.addEventListener('pointerdown', (inicio) => {
  if (inicio.button !== 0) return;
  const caja = marcas.getBoundingClientRect();
  const sonaba = !reproductor.parado;
  reproductor.parar();
  marcas.setPointerCapture(inicio.pointerId);
  let zona: Zona | null = null;
  let dibujo: HTMLElement | null = null;
  const mover = (e: PointerEvent): void => {
    if (!zona && Math.hypot(e.clientX - inicio.clientX, e.clientY - inicio.clientY) < ARRASTRE_MINIMO) return;
    const [x1, x2] = [inicio.clientX, e.clientX].map((v) => limitar((v - caja.left) / caja.width, 0, 1)).sort((a, b) => a - b) as [number, number];
    const [y1, y2] = [inicio.clientY, e.clientY].map((v) => limitar((v - caja.top) / caja.height, 0, 1)).sort((a, b) => a - b) as [number, number];
    zona = { x: x1, y: y1, ancho: x2 - x1, alto: y2 - y1 };
    dibujo?.remove();
    dibujo = dibujarZona(zona, '', 'nueva');
    marcas.append(dibujo);
  };
  const terminar = (e: PointerEvent): void => {
    marcas.removeEventListener('pointermove', mover);
    marcas.removeEventListener('pointerup', terminar);
    marcas.removeEventListener('pointercancel', terminar);
    dibujo?.remove();
    if (e.type === 'pointercancel') return;
    if (zona && zona.ancho > 0 && zona.alto > 0) void marcado.comentar(zona);
    else if (marcado.abierto) marcado.cerrar();
    else if (!sonaba) reproductor.alternar();
  };
  marcas.addEventListener('pointermove', mover);
  marcas.addEventListener('pointerup', terminar);
  marcas.addEventListener('pointercancel', terminar);
});
