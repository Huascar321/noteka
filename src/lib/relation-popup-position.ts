export function relationPopupPosition(anchor: HTMLElement, panelHeight: number, heightLimit = Infinity, boundary?: DOMRect) {
  const rect = anchor.getBoundingClientRect();
  if (!anchor.isConnected || !rect.height || rect.bottom <= 0 || rect.top >= innerHeight) return null;

  const margin = 12, gap = 6;
  const leftLimit = Math.max(0, boundary?.left ?? 0) + margin;
  const rightLimit = Math.min(innerWidth, boundary?.right ?? innerWidth) - margin;
  const width = Math.min(320, rightLimit - leftLimit);
  if (width <= 0) return null;
  const maxHeight = Math.min(heightLimit, innerHeight - 2 * margin);
  const height = Math.min(panelHeight, maxHeight);
  const below = innerHeight - rect.bottom - gap - margin;
  const above = rect.top - gap - margin;
  const placeBelow = below >= height || below >= above;
  return {
    width,
    left: Math.max(leftLimit, Math.min(rect.left, rightLimit - width)),
    top: placeBelow ? rect.bottom + gap : Math.max(margin, rect.top - height - gap),
    maxHeight: Math.max(0, Math.min(maxHeight, placeBelow ? below : above)),
  };
}
