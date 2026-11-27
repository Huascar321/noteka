export const CODE_LANGUAGE_CONTEXT = Symbol('code-language-preference');
const key = 'noteka.code-language-detection.v1';
type Store = Pick<Storage, 'getItem' | 'setItem'>;

export function readCodeLanguageDetection(store: () => Store): boolean {
  try { return store().getItem(key) === 'on'; } catch { return false; }
}

export function saveCodeLanguageDetection(enabled: boolean, store: () => Store): string {
  try { store().setItem(key, enabled ? 'on' : 'off'); return ''; }
  catch { return 'Detection preference applied. It could not be saved on this device.'; }
}
