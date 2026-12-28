import { Pixels, hex } from "./pixels";

type Props<T> = Partial<Omit<T, "style" | "dataset" | "children" | "autocomplete">> & {
  autocomplete?: "off";
  data?: Record<string, string>;
  vars?: Record<string, string>;
  aria?: Record<string, string>;
};

export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Props<HTMLElementTagNameMap[K]> = {},
  ...children: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const { data, vars, aria, ...rest } = props;
  const element = Object.assign(document.createElement(tag), rest) as HTMLElementTagNameMap[K];
  for (const [key, value] of Object.entries(data ?? {})) element.dataset[key] = value;
  for (const [key, value] of Object.entries(vars ?? {})) element.style.setProperty(`--${key}`, value);
  for (const [key, value] of Object.entries(aria ?? {})) element.setAttribute(`aria-${key}`, value);
  element.append(...children);
  return element;
}

export function byId<T extends HTMLElement = HTMLElement>(id: string): T {
  return document.getElementById(id) as T;
}

export function showTime(element: HTMLElement, time: string) {
  if (element.ariaLabel === time) return;
  element.ariaLabel = time;
  element.replaceChildren(...[...time].map((sign) => el("i", { className: sign === ":" ? "colon" : "" }, sign)));
}

const ICONS: Record<string, string[]> = {
  open: ["####...###", "#........#", "#.......##", "#......#.#", "......#...", "...#......", "#.#......#", "##.......#", "#........#", "###...####"],
  close: ["##......##", "###....###", ".###..###.", "..######..", "...####...", "...####...", "..######..", ".###..###.", "###....###", "##......##"],
  minimise: ["..........", "..........", "..........", "..........", "..........", "..........", "..........", "##########", "##########", ".........."],
  minus: ["..........", "..........", "..........", "..........", "##########", "##########", "..........", "..........", "..........", ".........."],
  plus: ["....##....", "....##....", "....##....", "....##....", "##########", "##########", "....##....", "....##....", "....##....", "....##...."],
};

export function paintIcon(canvas: HTMLCanvasElement, name: string, colour: string) {
  const icon = new Pixels(10, 10);
  icon.rows(0, 0, ICONS[name]!, { "#": hex(colour) });
  icon.show(canvas);
}

export function paintIcons(root: ParentNode, colour: string) {
  for (const canvas of root.querySelectorAll<HTMLCanvasElement>("canvas[data-icon]")) {
    paintIcon(canvas, canvas.dataset.icon!, colour);
  }
}
