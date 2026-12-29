import type { Nota, Proyecto, Vista } from './tipos.js';
import { dibujarZona, marcado } from './marcado.js';
import { pendiente, pintarNotas, type Acciones } from './notas.js';
import { reproductor } from './reproductor.js';
import { servicio } from './servicio.js';
import { avisar, buscar, crear, hora, intentar, limitar } from './util.js';

const CADA_CUANTO_MIRAR = 1500;
/** Así firma el programa lo que hace la persona (AUTOR en app/src/ordenes.rs). */
const PERSONA = 'Tú';

const marcas = buscar('marcas');
const pista = buscar('pista');
const pistaNotas = buscar('pista-notas');
const aguja = buscar('pista-aguja');
const tiempoAhora = buscar('tiempo-ahora');
const tiempoResto = buscar('tiempo-resto');
const reproducir = buscar('reproducir');
const comparar = buscar<HTMLButtonElement>('comparar');

let carpeta: string | null = null;
let proyecto: Proyecto | null = null;
let elegida: number | null = null;
let soloPendientes = true;
let zonasPintadas = '';

const versionDe = (numero: number) => proyecto?.versiones.find((v) => v.numero === numero) ?? null;

async function recibir(vista: Vista | null): Promise<void> {
  if (!vista) return;
  const otro = vista.carpeta !== carpeta;
  // Una lectura que salió antes puede llegar después de un cambio más reciente.
  if (!otro && proyecto && vista.proyecto.revision < proyecto.revision) return;
  const conocidas = otro ? 0 : (proyecto?.versiones.length ?? 0);
  carpeta = vista.carpeta;
  proyecto = vista.proyecto;
  const ultima = proyecto.versiones.at(-1);
  if (otro) {
    elegida = null;
    marcado.cerrar();
    marcado.quitarTramo();
    buscar('vacio').hidden = true;
    buscar('mandos').hidden = false;
    buscar('agregar-version').hidden = false;
    buscar('nombre').textContent = proyecto.nombre;
    if (ultima) await intentar(async () => {
      if (reproductor.antes) await reproductor.comparar(null);
      await reproductor.abrir(ultima);
      reproductor.irACuadro(0);
    });
  } else if (ultima && proyecto.versiones.length > conocidas) {
    if (ultima.autor === PERSONA) await verVersion(ultima.numero);
    else avisar(`${ultima.autor} añadió la versión ${ultima.numero}.`, { accion: ['Ver', () => void verVersion(ultima.numero)] });
  }
  pintar();
}

async function hacer(tarea: () => Promise<Vista | null>): Promise<boolean> {
  const vista = await intentar(tarea);
  await recibir(vista);
  return vista !== null;
}

async function verVersion(numero: number): Promise<void> {
  const version = versionDe(numero);
  if (!version || version.numero === reproductor.version?.numero) return;
  marcado.cerrar();
  await intentar(async () => {
    if (reproductor.antes) await reproductor.comparar(null);
    await reproductor.abrir(version);
  });
  pintar();
}

async function alternarComparar(): Promise<void> {
  marcado.cerrar();
  const actual = reproductor.version?.numero ?? 0;
  const previa = reproductor.antes ? null : (proyecto?.versiones.filter((v) => v.numero < actual).at(-1) ?? null);
  await intentar(() => reproductor.comparar(previa));
  pintar();
}

const acciones: Acciones = {
  elegir(nota) {
    elegida = nota.id;
    marcado.cerrar();
    reproductor.parar();
    reproductor.irASegundo(nota.desde);
    pintar();
  },
  responder: (n, texto) => void hacer(() => servicio.responder(n.id, texto)).then((bien) => { if (bien) vaciarRespuesta(); }),
  descartar: (n) => void hacer(() => servicio.descartar(n.id)),
  reabrir: (n, texto) => void (async () => {
    if (!(await hacer(() => servicio.reabrir(n.id)))) return;
    if (texto && (await hacer(() => servicio.responder(n.id, texto)))) vaciarRespuesta();
  })(),
  borrar(n) {
    if (confirm(`¿Borrar la nota ${n.id}? No se puede deshacer.`)) void hacer(() => servicio.borrar(n.id));
  },
  comparar: (n) => void intentar(async () => {
    const [previa, corregida] = [versionDe(n.version), versionDe(n.resuelta_en ?? 0)];
    if (!previa || !corregida) return;
    if (reproductor.antes) await reproductor.comparar(null);
    if (reproductor.version?.numero !== corregida.numero) await reproductor.abrir(corregida);
    await reproductor.comparar(previa);
    reproductor.irASegundo(n.desde);
    pintar();
  }),
};

function vaciarRespuesta(): void {
  const caja = document.querySelector<HTMLTextAreaElement>('.nota[aria-current="true"] textarea');
  if (caja) caja.value = '';
}

/** Lo que cambia al llegar datos o al elegir algo. */
function pintar(): void {
  if (!proyecto) return;
  const actual = reproductor.version?.numero;
  buscar('versiones').replaceChildren(...(proyecto.versiones.length > 1 ? proyecto.versiones : []).map((v) => {
    const b = crear('button', { textContent: `Versión ${v.numero}`, title: v.resumen, onclick: () => void verVersion(v.numero) });
    b.setAttribute('aria-pressed', String(v.numero === actual));
    return b;
  }));
  comparar.hidden = !reproductor.antes && !proyecto.versiones.some((v) => v.numero < (actual ?? 0));
  comparar.setAttribute('aria-pressed', String(reproductor.antes !== null));
  buscar('rotulo').hidden = !reproductor.antes;
  buscar('rotulo').textContent = `Versión ${actual}`;
  buscar('rotulo-antes').textContent = `Versión ${reproductor.antes?.numero}`;

  const notas = proyecto.notas.filter((n) => !soloPendientes || pendiente(n) || n.id === elegida).sort((a, b) => a.desde - b.desde);
  pintarNotas(notas, elegida, proyecto.notas.length > 0, acciones);
  const total = reproductor.duracion;
  pistaNotas.replaceChildren(...(total ? notas : []).map((n) => {
    const m = crear('button', { className: 'marca', title: `${n.id}. ${n.texto}`, onclick: () => acciones.elegir(n) });
    m.dataset['estado'] = n.estado;
    m.setAttribute('aria-label', `Nota ${n.id}, ${hora(n.desde)}`);
    m.style.left = `${limitar(n.desde / total, 0, 1) * 100}%`;
    if (n.hasta !== null) m.style.width = `calc(${((n.hasta - n.desde) / total) * 100}% + 12px)`;
    return m;
  }));
  zonasPintadas = '';
  pintarMomento();
}

const seVe = (n: Nota, cuadro: number, segundo: number): boolean =>
  n.hasta === null ? n.cuadro === cuadro : segundo >= n.desde - 1e-6 && segundo <= n.hasta + 1e-6;

/** Lo que cambia con cada cuadro: tiene que ser ligero. */
function pintarMomento(): void {
  const { cuadro, segundo, duracion } = reproductor;
  aguja.style.transform = `translateX(${duracion ? limitar(segundo / duracion, 0, 1) * 100 : 0}%)`;
  tiempoAhora.textContent = hora(segundo);
  tiempoResto.textContent = ` de ${hora(duracion)} · cuadro ${cuadro}`;
  reproducir.textContent = reproductor.parado ? 'Reproducir' : 'Parar';
  if (reproductor.parado) {
    pista.setAttribute('aria-valuemax', String(reproductor.ultimoCuadro));
    pista.setAttribute('aria-valuenow', String(cuadro));
    pista.setAttribute('aria-valuetext', hora(segundo));
  }
  const zonas = (proyecto?.notas ?? []).filter((n) => n.zona && (pendiente(n) || n.id === elegida) && seVe(n, cuadro, segundo));
  const clave = zonas.map((n) => n.id).join();
  if (clave === zonasPintadas) return;
  zonasPintadas = clave;
  marcas.querySelectorAll('.zona:not(.borrador)').forEach((z) => z.remove());
  for (const n of zonas) if (n.zona) marcas.append(dibujarZona(n.zona, String(n.id)));
}

function arrastrarPista(e: PointerEvent): void {
  if (e.button !== 0 || (e.target as HTMLElement).classList.contains('marca')) return;
  const caja = pista.getBoundingClientRect();
  const ir = (x: number): void =>
    reproductor.irACuadro(Math.round(limitar((x - caja.left) / caja.width, 0, 1) * reproductor.ultimoCuadro));
  marcado.cerrar();
  reproductor.parar();
  ir(e.clientX);
  pista.setPointerCapture(e.pointerId);
  const mover = (m: PointerEvent): void => ir(m.clientX);
  pista.addEventListener('pointermove', mover);
  pista.addEventListener('lostpointercapture', () => pista.removeEventListener('pointermove', mover), { once: true });
}

const TECLAS: Record<string, (e: KeyboardEvent) => void> = {
  ' ': () => { marcado.cerrar(); reproductor.alternar(); },
  arrowleft: (e) => { marcado.cerrar(); reproductor.mover(e.shiftKey ? -10 : -1); },
  arrowright: (e) => { marcado.cerrar(); reproductor.mover(e.shiftKey ? 10 : 1); },
  c: () => void marcado.comentar(null),
  i: () => marcado.empezarTramo(),
  o: () => marcado.terminarTramo(),
  escape: () => { marcado.cerrar(); marcado.quitarTramo(); },
};

addEventListener('keydown', (e) => {
  const donde = e.target as HTMLElement;
  if (!proyecto || e.ctrlKey || e.altKey || e.metaKey || donde.closest('textarea, select, dialog')) return;
  // La barra espaciadora sobre un botón es para ese botón.
  if (e.key === ' ' && donde.closest('button')) return;
  const accion = TECLAS[e.key.toLowerCase()];
  if (!accion) return;
  e.preventDefault();
  accion(e);
});

const alPulsar = (id: string, f: () => void): void => buscar(id).addEventListener('click', f);
alPulsar('abrir', () => void hacer(servicio.elegirVideo));
alPulsar('abrir-centro', () => void hacer(servicio.elegirVideo));
alPulsar('agregar-version', () => void hacer(servicio.elegirVersion));
alPulsar('anterior', () => { marcado.cerrar(); reproductor.mover(-1); });
alPulsar('siguiente', () => { marcado.cerrar(); reproductor.mover(1); });
alPulsar('reproducir', () => { marcado.cerrar(); reproductor.alternar(); });
alPulsar('comentar', () => void marcado.comentar(null));
alPulsar('desde', () => marcado.empezarTramo());
alPulsar('hasta', () => marcado.terminarTramo());
alPulsar('comparar', () => void alternarComparar());
alPulsar('conectar', () => void intentar(async () => {
  const ruta = await servicio.rutaServidor();
  buscar('mensaje-agente').textContent = `Añade a mi configuración de usuario un servidor MCP llamado visioneditorai, de tipo stdio, con el programa "${ruta}" y los argumentos --autor Claude.`;
  buscar('orden-agente').textContent = `claude mcp add --scope user visioneditorai -- "${ruta}" --autor Claude`;
  buscar<HTMLDialogElement>('dialogo-agente').showModal();
}));
alPulsar('copiar-mensaje', () => void intentar(async () => {
  await navigator.clipboard.writeText(buscar('mensaje-agente').textContent ?? '');
  buscar<HTMLDialogElement>('dialogo-agente').close();
  avisar('Mensaje copiado.');
}));
buscar<HTMLSelectElement>('velocidad').addEventListener('change', (e) =>
  reproductor.velocidad(Number((e.target as HTMLSelectElement).value)));
buscar('filtro').addEventListener('click', (e) => {
  const b = (e.target as HTMLElement).closest('button');
  if (!b) return;
  soloPendientes = b.dataset['filtro'] === 'pendientes';
  buscar('filtro').querySelectorAll('button').forEach((o) => o.setAttribute('aria-pressed', String(o === b)));
  pintar();
});
pista.addEventListener('pointerdown', arrastrarPista);
reproductor.alCambiar(pintarMomento);
marcado.alGuardar((nota, imagen) => hacer(() => servicio.crearNota(nota, imagen)));

async function mirarCambios(): Promise<void> {
  // Si falla una vez se reintenta sola: no se interrumpe con un aviso cada segundo.
  if (proyecto) await servicio.leer(proyecto.revision).then(recibir, () => {});
  setTimeout(() => void mirarCambios(), CADA_CUANTO_MIRAR);
}

await hacer(servicio.alIniciar);
void mirarCambios();
