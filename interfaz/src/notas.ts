import type { Estado, Nota } from './tipos.js';
import { buscar, crear, hora } from './util.js';

const lista = buscar('notas');
const NOMBRES: Record<Estado, string> = {
  abierta: 'Pendiente', en_curso: 'En curso', resuelta: 'Resuelta', descartada: 'Descartada',
};

export interface Acciones {
  elegir(nota: Nota): void;
  responder(nota: Nota, texto: string): void;
  descartar(nota: Nota): void;
  reabrir(nota: Nota, texto: string): void;
  borrar(nota: Nota): void;
  comparar(nota: Nota): void;
}

export const pendiente = (n: Nota): boolean => n.estado === 'abierta' || n.estado === 'en_curso';

const boton = (textContent: string, onclick: () => void, className = 'enlace'): HTMLButtonElement =>
  crear('button', { textContent, onclick, className });

function detalle(nota: Nota, acciones: Acciones, escrito: string): Node[] {
  const activa = pendiente(nota);
  const caja = crear('textarea', {
    rows: 2,
    maxLength: 4000,
    value: escrito,
    placeholder: activa ? 'Añade un detalle' : '¿Qué falta todavía?',
  });
  caja.setAttribute('aria-label', caja.placeholder);
  const enviar = (): void => {
    const texto = caja.value.trim();
    if (!activa) acciones.reabrir(nota, texto);
    else if (texto) acciones.responder(nota, texto);
    else caja.focus();
  };
  caja.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' || e.shiftKey || e.isComposing) return;
    e.preventDefault();
    enviar();
  });
  const botones = crear('div', { className: 'nota-acciones' }, boton(activa ? 'Enviar' : 'Reabrir', enviar, 'suave'));
  if (nota.resuelta_en) botones.append(boton('Comparar', () => acciones.comparar(nota), 'suave'));
  if (activa) botones.append(boton('Descartar', () => acciones.descartar(nota)));
  botones.append(boton('Borrar', () => acciones.borrar(nota)));
  return [caja, botones];
}

function tarjeta(nota: Nota, elegida: boolean, acciones: Acciones, escrito: string): HTMLElement {
  const punto = crear('span', { className: 'punto' });
  punto.dataset['estado'] = nota.estado;
  const momento = nota.hasta === null ? hora(nota.desde) : `${hora(nota.desde)} a ${hora(nota.hasta)}`;
  const li = crear('li', { className: 'nota', tabIndex: 0 },
    crear('div', { className: 'nota-cabeza' }, punto, `${nota.id} · ${momento} · ${NOMBRES[nota.estado]}`),
    crear('p', { className: 'nota-texto', textContent: nota.texto }));
  li.dataset['id'] = String(nota.id);
  li.setAttribute('aria-current', String(elegida));
  for (const m of nota.mensajes) {
    li.append(crear('div', { className: 'mensaje' }, crear('b', { textContent: m.autor }), crear('p', { textContent: m.texto })));
  }
  if (elegida) li.append(...detalle(nota, acciones, escrito));
  li.addEventListener('click', () => { if (!elegida) acciones.elegir(nota); });
  li.addEventListener('keydown', (e) => { if (e.target === li && e.key === 'Enter') acciones.elegir(nota); });
  return li;
}

export function pintarNotas(notas: Nota[], elegida: number | null, hayMas: boolean, acciones: Acciones): void {
  // Al llegar un cambio del agente no se pierde lo que la persona está escribiendo.
  const previa = lista.querySelector<HTMLTextAreaElement>('.nota[aria-current="true"] textarea');
  const misma = previa?.closest<HTMLElement>('.nota')?.dataset['id'] === String(elegida);
  const escrito = misma && previa ? previa.value : '';
  const enfocada = misma && previa === document.activeElement;
  const cursor = previa?.selectionStart ?? 0;
  const altura = lista.scrollTop;
  lista.replaceChildren(...notas.map((n) => tarjeta(n, n.id === elegida, acciones, n.id === elegida ? escrito : '')));
  if (!notas.length) {
    lista.append(crear('li', {
      className: 'nada',
      textContent: hayMas ? 'No queda nada pendiente.' : 'Arrastra sobre la imagen para dejar la primera nota.',
    }));
  }
  lista.scrollTop = altura;
  if (enfocada) {
    const caja = lista.querySelector<HTMLTextAreaElement>('.nota[aria-current="true"] textarea');
    caja?.focus();
    caja?.setSelectionRange(cursor, cursor);
  }
}
