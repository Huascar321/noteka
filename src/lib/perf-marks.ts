// Marcas de rendimiento para el arnés de la fase 9 (docs/performance.md).
// Cuestan microsegundos, no cambian el comportamiento y se emiten una vez por documento.
export type PerfMark = 'noteka:shell-mounted' | 'noteka:home-ready';

export function markOnce(name: PerfMark): void {
  if (typeof performance === 'undefined' || typeof performance.mark !== 'function') return;
  if (performance.getEntriesByName(name, 'mark').length) return;
  performance.mark(name);
}
