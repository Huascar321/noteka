export type BoardItem<Item, State extends string> = {
  id: string;
  title: string;
  state: State | null;
  value: Item;
};

export type BoardPlacement<State extends string> = {
  id: string;
  state: State;
  beforeId: string | null;
};

export type BoardCardControls = {
  movable?: boolean;
  moving?: boolean;
  preview?: boolean;
  dragging?: boolean;
  dropBefore?: boolean;
  onmove?: (anchor: HTMLButtonElement) => void;
  onpointerstart?: (event: PointerEvent) => void;
  onclickcapture?: (event: MouseEvent) => void;
};
