import type { NuevaNota, Vista } from './tipos.js';

interface Tauri {
  core: {
    invoke<T>(orden: string, args?: Record<string, unknown>): Promise<T>;
    convertFileSrc(ruta: string): string;
  };
}

const { invoke, convertFileSrc } = (window as unknown as { __TAURI__: Tauri }).__TAURI__.core;

/** Órdenes del programa. Coinciden con app/src/ordenes.rs. */
export const servicio = {
  alIniciar: () => invoke<Vista | null>('al_iniciar'),
  elegirVideo: () => invoke<Vista | null>('elegir_video'),
  elegirVersion: () => invoke<Vista | null>('elegir_version'),
  leer: (revision: number) => invoke<Vista | null>('leer', { revision }),
  crearNota: (nota: NuevaNota, imagen: string | null) => invoke<Vista>('crear_nota', { nota, imagen }),
  responder: (id: number, mensaje: string) => invoke<Vista>('responder_nota', { id, mensaje }),
  descartar: (id: number) => invoke<Vista>('descartar_nota', { id }),
  reabrir: (id: number) => invoke<Vista>('reabrir_nota', { id }),
  borrar: (id: number) => invoke<Vista>('borrar_nota', { id }),
  rutaServidor: () => invoke<string>('ruta_servidor'),
  urlVideo: (ruta: string) => convertFileSrc(ruta),
};
