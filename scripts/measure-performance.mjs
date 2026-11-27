// Arnés de medición de la fase 9. Ver docs/performance.md.
import { writeResult } from './perf/common.mjs';

const LEVELS = {
  static: 'Tamaños de artefactos, caches de build, temporales y composición del bundle/binarios. No abre la app.',
  headless: 'WebKit/Chromium headless con el bridge y corpus sintético de 1.000/8.000 entidades.',
  native: 'Host Tauri real sobre un workspace sintético. Requiere NOTEKA_NATIVE_SCREEN=1 (usa la pantalla).',
  data: 'Inventario de sólo lectura de las carpetas de Noteka del usuario; resultado fuera de Git.',
};
const HELP = `Uso: node scripts/measure-performance.mjs <nivel> [opciones]

Niveles:
${Object.entries(LEVELS).map(([name, text]) => `  ${name.padEnd(9)} ${text}`).join('\n')}

Opciones:
  --empty            Escribe sólo los metadatos del entorno (prueba del formato).
  --repetitions=N    headless/native: repeticiones por combinación (por defecto 3).
  --sizes=1000,8000  headless: tamaños de corpus.
  --engines=webkit,chromium  headless: motores.
  --modes=release,dev        native: modos a medir.

Resultados: output/performance/<fecha>-<nivel>-<commit>.json (ignorado por Git).`;

const [level, ...rest] = process.argv.slice(2);
if (!level || level === '--help' || level === '-h') { console.log(HELP); process.exit(level ? 0 : 1); }
if (!LEVELS[level]) { console.error(`Nivel desconocido: ${level}\n\n${HELP}`); process.exit(1); }
const options = Object.fromEntries(rest.map(arg => {
  const match = arg.match(/^--([a-z-]+)(?:=(.*))?$/);
  if (!match) throw new Error(`Opción inválida: ${arg}`);
  return [match[1], match[2] ?? true];
}));

const data = options.empty ? { empty: true } : await (await import(`./perf/${level}.mjs`)).measure(options);
const { file } = writeResult(level, data);
console.log(`Resultado: ${file}`);
