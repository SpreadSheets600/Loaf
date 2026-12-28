import { Pixels, hex, mix, noise } from "./pixels";
import type { TreeKind } from "./api";

interface Kind {
  leaf: string;
  light: string;
  dark: string;
  line: string;
  bark: string;
  fruit: string;
  fruitAt: number;
}

const KINDS: Record<TreeKind, Kind> = {
  cherry: { leaf: "#f4a3b8", light: "#ffd3dc", dark: "#d9738f", line: "#6b2f45", bark: "#7a4a3c", fruit: "#ffffff", fruitAt: 0.6 },
  maple: { leaf: "#e5672f", light: "#ffa04d", dark: "#b9401f", line: "#5a1f14", bark: "#6f4a33", fruit: "#ffd15c", fruitAt: 0.65 },
  lemon: { leaf: "#5ea653", light: "#93cf6c", dark: "#3b7a45", line: "#1c4230", bark: "#7b5a3a", fruit: "#ffdd3f", fruitAt: 0.6 },
  pine: { leaf: "#3d8a6b", light: "#67b38a", dark: "#256350", line: "#123a33", bark: "#6b4733", fruit: "#f4d35e", fruitAt: 0.75 },
};

export const TREE_WIDTH = 60;
export const TREE_HEIGHT = 66;
const POT_TOP = TREE_HEIGHT - 13;
const MIDDLE = 30;

const CROWN = [
  { x: 0, y: -25, r: 10, at: 0.12 },
  { x: -10, y: -19, r: 8.5, at: 0.24 },
  { x: 10, y: -20, r: 9, at: 0.32 },
  { x: -5, y: -31, r: 8.5, at: 0.44 },
  { x: 7, y: -32, r: 8.5, at: 0.52 },
  { x: -16, y: -25, r: 6.5, at: 0.62 },
  { x: 17, y: -26, r: 6.5, at: 0.68 },
];

export function drawTree(name: TreeKind, growth: number, frame: number, upset: boolean): Pixels {
  const kind = KINDS[name];
  const tired = (colour: string) => (upset ? mix(hex(colour), hex("#8d8a78"), 0.45) : hex(colour));
  const tree = new Pixels(TREE_WIDTH, TREE_HEIGHT);
  const sway = upset ? Math.sin(frame * 1.3) * 1.4 : Math.sin(frame / 9) * 0.8;
  const grown = Math.min(1, Math.max(0, growth));

  const trunk = new Pixels(TREE_WIDTH, TREE_HEIGHT);
  const tall = 5 + Math.min(1, grown * 1.25) * 24;
  const thick = 0.6 + grown * 2.2;
  for (let step = 0; step <= tall; step++) {
    const up = step / tall;
    const x = MIDDLE + Math.sin(up * 2.6) * 2.2 * grown + sway * up;
    trunk.oval(x, POT_TOP - step, thick * (1.25 - up * 0.6), 1, hex(grown < 0.12 ? "#7fae5b" : kind.bark));
  }
  trunk.outline(hex(grown < 0.12 ? "#2f5b34" : "#38211d"));
  tree.stamp(trunk, 0, 0);

  if (grown < 0.12) {
    const leaves = new Pixels(TREE_WIDTH, TREE_HEIGHT);
    const reach = 2.4 + grown * 14;
    const top = POT_TOP - tall;
    leaves.oval(MIDDLE - reach + sway, top - 0.6, reach, 1.8, tired("#93cf6c"));
    leaves.oval(MIDDLE + reach + sway, top - 1.6, reach, 1.8, tired("#6fb555"));
    leaves.outline(hex("#2f5b34"));
    tree.stamp(leaves, 0, 0);
  } else {
    const crown = new Pixels(TREE_WIDTH, TREE_HEIGHT);
    const lift = (1 - Math.min(1, grown * 1.25)) * 20;
    if (name === "pine") {
      const tiers = 2 + Math.round(grown * 3);
      const height = 8 + grown * 34;
      for (let tier = 0; tier < tiers; tier++) {
        const top = POT_TOP - 8 - grown * 4 - height + (height / tiers) * tier;
        const deep = height / tiers + 4;
        for (let row = 0; row < deep; row++) {
          const wide = 1 + ((tier + 1.2) / tiers) * (row / deep) * (7 + grown * 12);
          for (let x = -wide; x <= wide; x++) {
            const shade = row > deep - 3 ? kind.dark : x < -wide * 0.25 && row < deep - 4 ? kind.light : kind.leaf;
            crown.set(MIDDLE + x + sway * (1 - tier / tiers), top + row, tired(shade));
          }
        }
      }
    } else {
      const blobs = CROWN.map((blob) => ({ ...blob, r: blob.r * Math.min(1, Math.max(0, (grown - blob.at) / 0.3 + 0.35)) }))
        .filter((blob) => grown >= blob.at);
      const place = (blob: (typeof blobs)[number]) => [MIDDLE + blob.x * (0.5 + grown / 2) + sway * 1.4, POT_TOP + blob.y + lift] as const;
      for (const blob of blobs) {
        const [x, y] = place(blob);
        crown.oval(x, y + 1, blob.r + 0.5, blob.r * 0.92, tired(kind.dark));
      }
      for (const blob of blobs) {
        const [x, y] = place(blob);
        crown.oval(x, y - 0.8, blob.r * 0.94, blob.r * 0.78, tired(kind.leaf));
      }
      for (const blob of blobs) {
        const [x, y] = place(blob);
        crown.oval(x - blob.r * 0.25, y - blob.r * 0.42, blob.r * 0.5, blob.r * 0.3, tired(kind.light));
      }
    }
    const count = Math.round(Math.max(0, grown - kind.fruitAt) * 45);
    for (let index = 0; index < count; index++) {
      const x = Math.round(MIDDLE + (noise(index + 3) - 0.5) * 40);
      const y = Math.round(10 + noise(index + 40) * 34);
      if (!crown.get(x, y) || !crown.get(x + 2, y + 2) || !crown.get(x - 1, y - 1)) continue;
      crown.rect(x, y, 2, 2, tired(kind.fruit));
      if (name === "lemon") crown.set(x + 1, y + 1, tired("#e0a92b"));
    }
    crown.outline(hex(kind.line));
    tree.stamp(crown, 0, 0);
  }

  const pot = new Pixels(TREE_WIDTH, TREE_HEIGHT);
  for (let row = 0; row < 9; row++) {
    const wide = 8 - row * 0.3;
    for (let x = -wide; x <= wide; x++) {
      pot.set(MIDDLE + x, POT_TOP + 3 + row, hex(x > wide * 0.45 ? "#2c6f86" : x < -wide * 0.6 ? "#7cc4cf" : "#4a9db0"));
    }
  }
  pot.rect(MIDDLE - 9, POT_TOP, 19, 3, hex("#62b3c0"));
  pot.rect(MIDDLE - 9, POT_TOP, 19, 1, hex("#a3dde0"));
  for (let x = -5; x <= 5; x += 5) pot.rect(MIDDLE + x, POT_TOP + 6, 2, 2, hex("#fff1c9"));
  pot.outline(hex("#173b4b"));
  pot.rect(0, TREE_HEIGHT - 1, TREE_WIDTH, 1, 0);
  tree.stamp(pot, 0, 0);

  const falling = upset ? 9 : grown > 0.45 ? 2 : 0;
  for (let index = 0; index < falling; index++) {
    const time = (frame * (upset ? 1.3 : 0.45) + noise(index) * 60) % 60;
    const x = 8 + noise(index + 9) * 44 + Math.sin(time / 6 + index) * 3;
    const y = POT_TOP - 26 + time * 0.6;
    if (y < TREE_HEIGHT - 2) tree.rect(Math.round(x), Math.round(y), 2, 1, tired(index % 2 ? kind.leaf : kind.dark));
  }
  return tree;
}
