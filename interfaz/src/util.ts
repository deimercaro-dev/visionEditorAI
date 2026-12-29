export function buscar<T extends HTMLElement>(id: string): T {
  const e = document.getElementById(id);
  if (!e) throw new Error(`Falta #${id}`);
  return e as T;
}

/** Crea un elemento. El texto entra siempre como texto, nunca como HTML. */
export function crear<K extends keyof HTMLElementTagNameMap>(
  etiqueta: K,
  datos: Partial<HTMLElementTagNameMap[K]> = {},
  ...hijos: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const e = Object.assign(document.createElement(etiqueta), datos);
  e.append(...hijos);
  return e;
}

export const limitar = (v: number, min: number, max: number): number => Math.min(Math.max(v, min), max);

/** 70.5 → «1:10,50» */
export function hora(segundos: number): string {
  const centesimas = Math.floor(segundos * 100 + 0.01);
  const minutos = Math.floor(centesimas / 6000);
  const resto = ((centesimas % 6000) / 100).toFixed(2).padStart(5, '0');
  return `${minutos}:${resto.replace('.', ',')}`;
}

export function avisar(texto: string, opciones: { fallo?: boolean; accion?: [string, () => void] } = {}): void {
  const aviso = crear('div', { className: opciones.fallo ? 'aviso fallo' : 'aviso' }, texto);
  if (opciones.accion) {
    const [nombre, hacer] = opciones.accion;
    aviso.append(crear('button', { textContent: nombre, onclick: () => { aviso.remove(); hacer(); } }));
  }
  buscar('avisos').append(aviso);
  setTimeout(() => aviso.remove(), opciones.accion || opciones.fallo ? 9000 : 3500);
}

/** Ejecuta y, si falla, lo cuenta en pantalla. Devuelve null en ese caso. */
export async function intentar<T>(tarea: () => Promise<T>): Promise<T | null> {
  try {
    return await tarea();
  } catch (e) {
    avisar(e instanceof Error ? e.message : String(e), { fallo: true });
    return null;
  }
}
