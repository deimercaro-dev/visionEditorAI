// Prepara la interfaz en interfaz/dist. Solo necesita Node: no descarga nada.
import { cp, mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { stripTypeScriptTypes } from 'node:module';

const base = new URL('../interfaz/', import.meta.url);
const destino = new URL('dist/', base);

await rm(destino, { recursive: true, force: true });
await mkdir(destino, { recursive: true });
for (const archivo of ['index.html', 'estilo.css']) await cp(new URL(archivo, base), new URL(archivo, destino));
for (const archivo of await readdir(new URL('src/', base))) {
  const codigo = await readFile(new URL(`src/${archivo}`, base), 'utf8');
  await writeFile(new URL(archivo.replace(/\.ts$/, '.js'), destino), stripTypeScriptTypes(codigo));
}
console.log('Interfaz lista en interfaz/dist');
