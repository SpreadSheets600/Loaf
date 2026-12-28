import { type Colour, Pixels, hex, mix } from "./pixels";
import type { Coat } from "./api";

export type Pose = "asleep" | "sitting" | "cross";

interface Fur {
  base: string;
  dark: string;
  light: string;
  line: string;
  eye: string;
  pattern: "stripes" | "tuxedo" | "patches" | "plain";
}

const FURS: Record<Coat, Fur> = {
  ginger: { base: "#f7ab5e", dark: "#e2823c", light: "#fff3e0", line: "#6b3420", eye: "#5f9e4a", pattern: "stripes" },
  tuxedo: { base: "#4d556b", dark: "#3b4256", light: "#fbf8f1", line: "#1d2130", eye: "#f3cf4d", pattern: "tuxedo" },
  silver: { base: "#bcc6d0", dark: "#8f9ba8", light: "#f6f8f9", line: "#434c5a", eye: "#4aa39b", pattern: "stripes" },
  snow: { base: "#fdf8ef", dark: "#eaddca", light: "#ffffff", line: "#7b6455", eye: "#58a0dc", pattern: "plain" },
  calico: { base: "#fdf6ea", dark: "#f2a052", light: "#ffffff", line: "#5a3b32", eye: "#7ba342", pattern: "patches" },
};

export const CAT_WIDTH = 56;
export const CAT_HEIGHT = 44;
const FLOOR = CAT_HEIGHT - 2;
const PINK = "#ff9f9a";
const SOOT = "#5b5052";
const PLUMP = 2.5;

const EAR = ["..aa.....", ".aaaa....", ".appaa...", "aapppaa..", "aappppaa.", "aapppppaa", "aaaaaaaaa", ".aaaaaaaa"];
const FLAT_EAR = ["aaaa......", "apppaaa...", ".apppaaaa.", "..aaaaaaaa", "....aaaaaa"];
const ROUND_EYE = [".iiii.", "iwwiii", "iwwiii", "iiiiii", "ieeiwi", "eeeeee", ".eeee."];
const RINGED_EYE = [".eeee.", "ewwiie", "ewwiie", "eiiiie", "eiiiwe", "eeiiee", ".eeee."];
const CROSS_EYE = ["ll....", "llll..", "iwwlll", "iwwiii", "iiiiii", "ieeiwi", ".eeee."];
const HAPPY_EYE = ["..ll..", ".l..l.", "l....l"];
const SLEEPY_EYE = ["l....l", ".l..l.", "..ll.."];

export const isHappy = (frame: number) => frame % 90 >= 62;

function furred(fur: Fur, left: number, top: number, right: number, bottom: number, spots: (x: number, y: number) => string | undefined) {
  const base = hex(fur.base);
  const shine = mix(base, hex("#ffffff"), 0.22);
  const shade = mix(base, hex(fur.dark), 0.45);
  return (x: number, y: number): Colour => {
    const spot = spots(x, y);
    if (spot) return hex(spot);
    const across = (x - left) / (right - left);
    const down = (y - top) / (bottom - top);
    if (((across - 0.5) / 0.3) ** 2 + ((down - 0.08) / 0.12) ** 2 < 1) return shine;
    if (down > 0.84 || across > 0.93) return shade;
    return base;
  };
}

function drawHead(fur: Fur, pose: Pose, frame: number): Pixels {
  const layer = new Pixels(40, 32);
  const [cx, cy] = [19.5, 18.5];
  const cross = pose === "cross";
  const base = hex(fur.base);
  const light = hex(fur.light);
  const line = hex(fur.line);
  const pink = hex(PINK);
  const patches = fur.pattern === "patches";
  const leftEar = { a: patches ? hex(fur.dark) : base, p: pink };
  const rightEar = { a: patches ? hex(SOOT) : base, p: pink };

  if (cross) {
    layer.rows(1, 8, FLAT_EAR, leftEar);
    layer.rows(29, 8, FLAT_EAR, rightEar, true);
  } else {
    const twitch = frame % 47 >= 45 ? 1 : 0;
    layer.rows(4, 2, EAR, leftEar);
    layer.rows(27 + twitch, 2 + twitch, EAR, rightEar, true);
  }

  layer.oval(cx, cy, cross ? 17.4 : 16.6, 11.6, furred(fur, 3, 7, 36, 30, (x, y) => {
    const side = Math.abs(x - cx);
    if (fur.pattern === "stripes") {
      if ((side < 1 && y < 13) || (side > 3 && side < 5 && y < 11)) return fur.dark;
      if (side > 13.5 && (y === 17 || y === 21)) return fur.dark;
    }
    if (patches && x < 15 - (y - 7) * 0.5) return fur.dark;
    if (patches && x > 23 + (y - 7) * 0.7) return SOOT;
    return undefined;
  }), PLUMP);

  if (fur.pattern !== "plain") {
    layer.oval(cx - 3, cy + 6.5, 4.6, 3.7, light);
    layer.oval(cx + 3, cy + 6.5, 4.6, 3.7, light);
  }
  if (fur.pattern === "tuxedo") layer.rows(17, 7, [".llll.", ".llll.", "..ll..", "..ll..", "..ll..", "..ll..", ".llll.", ".llll.", "llllll", "llllll"], { l: light });
  layer.outline(line);

  const lid = fur.pattern === "tuxedo" ? hex("#dfe3ee") : line;
  const eyes = { w: hex("#ffffff"), i: hex("#2a1c22"), e: hex(fur.eye), l: line };
  const both = (top: number, art: string[], colours: Record<string, Colour>) => {
    layer.rows(7, top, art, colours);
    layer.rows(27, top, art, colours, art === CROSS_EYE);
  };
  const blink = frame % 34 >= 32;
  if (pose === "asleep") both(18, SLEEPY_EYE, { l: lid });
  else if (cross) both(15, CROSS_EYE, eyes);
  else if (isHappy(frame)) both(17, HAPPY_EYE, { l: lid });
  else if (blink) both(19, ["llllll"], { l: lid });
  else both(15, fur.pattern === "tuxedo" ? RINGED_EYE : ROUND_EYE, eyes);

  layer.rows(18, 21, ["pppp", ".pp."], { p: hex("#ef7f83") });
  if (cross) layer.rows(17, 24, [".llll.", "l....l"], { l: line });
  else layer.rows(16, 23, ["l..ll..l", ".ll..ll."], { l: line });

  const blush = { p: mix(base, hex("#ff7f86"), 0.62) };
  layer.rows(4, 23, [".ppp.", "ppppp", ".ppp."], blush);
  layer.rows(31, 23, [".ppp.", "ppppp", ".ppp."], blush);
  return layer;
}

function tail(layer: Pixels, points: [number, number][], thick: number, fur: Fur) {
  points.forEach(([x, y], index) => {
    const tip = index > points.length * 0.74;
    const band = fur.pattern === "stripes" && index % 8 < 3;
    const colour = tip ? (fur.pattern === "tuxedo" ? fur.light : fur.dark) : band ? fur.dark : fur.base;
    layer.oval(x, y, thick, thick, hex(colour));
  });
}

function curve(count: number, at: (t: number) => [number, number]): [number, number][] {
  return Array.from({ length: count }, (_, index) => at(index / (count - 1)));
}

export function drawCat(coat: Coat, pose: Pose, frame: number): Pixels {
  const fur = FURS[coat];
  const line = hex(fur.line);
  const light = hex(fur.light);
  const cat = new Pixels(CAT_WIDTH, CAT_HEIGHT);
  const part = (draw: (layer: Pixels) => void) => {
    const layer = new Pixels(CAT_WIDTH, CAT_HEIGHT);
    draw(layer);
    layer.rect(0, FLOOR, CAT_WIDTH, 2, 0);
    layer.outline(line);
    cat.stamp(layer, 0, 0);
  };
  const paws = (...places: number[]) => {
    for (const x of places) part((layer) => layer.oval(x, FLOOR - 1.5, 3.6, 2.6, light));
  };
  const collar = (x: number, y: number) => {
    cat.rows(x, y, ["rrrrrrrrrrrrrr", ".rrrrrrrrrrrr."], { r: hex("#e0503f") });
    cat.rows(x + 4, y + 1, [".llll.", "lyyyyl", "lywyyl", "lyllyl", ".llll."], { l: hex("#8a5a17"), y: hex("#ffd766"), w: hex("#fff8dc") });
  };

  if (pose === "sitting") {
    const swish = Math.sin(frame / 5) * 2.5;
    part((layer) => tail(layer, curve(32, (t) => [36 + Math.sin(t * 1.9) * 13 + swish * t, FLOOR - 3 - t * t * 17]), 2.7, fur));
    part((layer) => {
      layer.oval(27.5, FLOOR - 5, 11, 12, furred(fur, 17, 25, 38, 42, (x, y) => {
        if (fur.pattern === "stripes" && y % 5 < 2 && Math.abs(x - 27.5) > 7) return fur.dark;
        if (fur.pattern === "patches" && x > 31) return SOOT;
        return undefined;
      }), PLUMP);
      if (fur.pattern !== "plain") layer.oval(27.5, FLOOR - 5, 6, 8, light);
    });
    paws(23, 32);
    cat.stamp(drawHead(fur, pose, frame), 8, isHappy(frame) && frame % 8 < 4 ? 0 : -1);
    collar(21, 30);
    return cat;
  }

  const breath = pose === "asleep" && frame % 24 < 12 ? 1 : 0;
  if (pose === "cross") {
    const flick = Math.sin(frame * 1.1) * 1.5;
    part((layer) => tail(layer, curve(28, (t) => [45 + Math.sin(t * 2.6) * 3 + flick * t, FLOOR - 10 - t * 21]), 3.4, fur));
  }
  part((layer) =>
    layer.oval(36, FLOOR - 7, 15.7, 11.7 + breath, furred(fur, 20, 23, 52, 42, (x, y) => {
      if (fur.pattern === "stripes" && y < FLOOR - 8 + ((x >> 2) % 2) * 2 && (x + (y >> 2)) % 7 < 3) return fur.dark;
      if (fur.pattern === "patches" && (x - 44) ** 2 + (y - 27) ** 2 < 60) return SOOT;
      if (fur.pattern === "patches" && (x - 33) ** 2 + (y - 24) ** 2 < 20) return fur.dark;
      return undefined;
    }), PLUMP),
  );
  if (pose === "asleep") {
    part((layer) => tail(layer, curve(34, (t) => [50 - t * 18, FLOOR - 3.5 + Math.sin(t * Math.PI) * 1.2]), 2.8, fur));
    cat.stamp(drawHead(fur, pose, frame), 0, FLOOR - 31 - breath);
    paws(14, 25);
    return cat;
  }
  paws(14, 24, 45);
  cat.stamp(drawHead(fur, pose, frame), 0, FLOOR - 33);
  return cat;
}
