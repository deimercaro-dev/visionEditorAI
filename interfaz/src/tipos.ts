// Los mismos datos que define el núcleo en crates/nucleo/src/modelo.rs.

export type Estado = 'abierta' | 'en_curso' | 'resuelta' | 'descartada';

/** Va de 0 a 1 dentro del cuadro. */
export interface Zona { x: number; y: number; ancho: number; alto: number }

export interface Medidas { fps: number; duracion: number; ancho: number; alto: number }

export interface Mensaje { autor: string; texto: string; fecha: number }

export interface Nota {
  id: number;
  version: number;
  desde: number;
  hasta: number | null;
  cuadro: number;
  zona: Zona | null;
  texto: string;
  autor: string;
  estado: Estado;
  mensajes: Mensaje[];
  resuelta_en: number | null;
  fecha: number;
}

export interface NuevaNota {
  version: number;
  desde: number;
  hasta: number | null;
  zona: Zona | null;
  texto: string;
}

export interface Version {
  numero: number;
  ruta: string;
  autor: string;
  resumen: string;
  fecha: number;
  medidas: Medidas | null;
}

export interface Proyecto {
  revision: number;
  nombre: string;
  versiones: Version[];
  notas: Nota[];
}

export interface Vista { carpeta: string; proyecto: Proyecto }
