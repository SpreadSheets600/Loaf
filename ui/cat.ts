import { type Colour, Pixels, hex } from "./pixels";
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
  ginger: { base: "#ee9b4f", dark: "#cf7331", light: "#fff1dc", line: "#5c2b17", eye: "#3b6b35", pattern: "stripes" },
  tuxedo: { base: "#3c4354", dark: "#2d3342", light: "#f7f5ee", line: "#151924", eye: "#e8c53f", pattern: "tuxedo" },
  silver: { base: "#aab4bd", dark: "#7c8893", light: "#eff3f4", line: "#38414c", eye: "#3c7a76", pattern: "stripes" },
  snow: { base: "#f8f2e8", dark: "#e3d6c3", light: "#ffffff", line: "#6b5648", eye: "#3f7fb8", pattern: "plain" },
  calico: { base: "#fbf3e6", dark: "#e88f42", light: "#ffffff", line: "#4a3029", eye: "#5b7d33", pattern: "patches" },
};

export const CAT_WIDTH = 56;
export const CAT_HEIGHT = 44;
const FLOOR = CAT_HEIGHT - 2;

function bodyPaint(fur: Fur, spots: (x: number, y: number) => number) {
  const base = hex(fur.base);
  const dark = hex(fur.dark);
  return (x: number, y: number): Colour => {
    const spot = spots(x, y);
    if (spot === 1) return dark;
    if (spot === 2) return hex("#4b4142");
    return base;
  };
}

function head(fur: Fur, pose: Pose, blink: boolean): Pixels {
  const layer = new Pixels(28, 26);
  const base = hex(fur.base);
  const dark = hex(fur.dark);
  const light = hex(fur.light);
  const pink = hex("#f0948f");
  const calico = fur.pattern === "patches";
  const leftEar = calico ? dark : base;
  const rightEar = calico ? hex("#4b4142") : base;
  const cross = pose === "cross";

  if (cross) {
    layer.rows(1, 6, ["aa......", "aaaaa...", ".apaaaa.", "..aaaaaa", "...aaaaa"], { a: leftEar, p: pink });
    layer.rows(18, 6, ["aa......", "aaaaa...", ".apaaaa.", "..aaaaaa", "...aaaaa"], { a: rightEar, p: pink }, true);
  } else {
    const ear = ["..a.....", ".aaa....", ".apaa...", "aappaa..", "aapppaa.", "aaappaaa", "aaaaaaaa"];
    layer.rows(3, 2, ear, { a: leftEar, p: pink });
    layer.rows(17, 2, ear, { a: rightEar, p: pink }, true);
  }

  layer.oval(13.5, 15, 11.6, 8.8, (x, y) => {
    if (fur.pattern === "stripes") {
      if (y < 11 && (x === 13 || x === 14 || x === 10 || x === 17) && y > (x === 10 || x === 17 ? 7 : 5)) return dark;
      if ((x < 5 || x > 22) && (y === 14 || y === 17)) return dark;
    }
    if (calico && x < 10 && y < 13) return dark;
    if (calico && x > 17 && y < 14) return hex("#4b4142");
    return base;
  });
  if (fur.pattern !== "plain") {
    layer.oval(10.6, 19.4, 4.3, 3.6, light);
    layer.oval(16.4, 19.4, 4.3, 3.6, light);
    if (fur.pattern === "tuxedo") layer.rows(12, 12, [".ll.", ".ll.", "llll"], { l: light });
  }
  layer.outline(hex(fur.line));

  const ink = hex(fur.line);
  if (pose === "asleep" || (blink && !cross)) {
    const lid = fur.pattern === "tuxedo" ? hex("#c9cedb") : ink;
    layer.rows(6, 15, ["l..l", ".ll."], { l: lid });
    layer.rows(18, 15, ["l..l", ".ll."], { l: lid });
  } else {
    const colours = { w: hex("#ffffff"), i: hex("#17131a"), e: hex(fur.eye), l: ink };
    const eye = cross
      ? ["ll...", ".lll.", ".eie.", ".eie."]
      : [".eee.", "eiiwe", "eiiie", ".eie."];
    layer.rows(6, cross ? 12 : 13, eye, colours);
    layer.rows(17, cross ? 12 : 13, eye, colours, cross);
  }
  layer.rows(12, 17, ["pppp", ".pp."], { p: pink });
  if (cross) layer.rows(11, 20, [".llll.", "l....l"], { l: ink });
  else layer.rows(10, 19, ["l..ll..l", ".ll..ll."], { l: ink });
  if (!cross) {
    layer.rows(4, 18, ["pp"], { p: pink });
    layer.rows(22, 18, ["pp"], { p: pink });
  }
  return layer;
}

function tail(layer: Pixels, points: [number, number][], thick: number, fur: Fur) {
  const base = hex(fur.base);
  const dark = hex(fur.dark);
  points.forEach(([x, y], index) => {
    const tip = index > points.length * 0.78;
    const band = fur.pattern === "stripes" && index % 7 < 2;
    const colour = tip ? (fur.pattern === "tuxedo" ? hex(fur.light) : dark) : band ? dark : base;
    layer.oval(x, y, thick, thick, colour);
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
  const part = (draw: (layer: Pixels) => void, x = 0, y = 0) => {
    const layer = new Pixels(CAT_WIDTH, CAT_HEIGHT);
    draw(layer);
    layer.outline(line);
    cat.stamp(layer, x, y);
  };
  const flatten = (layer: Pixels) => layer.rect(0, FLOOR, CAT_WIDTH, 2, 0);

  if (pose === "sitting") {
    const swish = Math.sin(frame / 5) * 3;
    part((layer) => {
      tail(layer, curve(30, (t) => [36 + Math.sin(t * 2.4) * 10, FLOOR - 3 - t * (13 + swish) - Math.sin(t * 5) * 1.5]), 2.2, fur);
      flatten(layer);
    });
    part((layer) => {
      layer.oval(28, FLOOR - 7, 12, 13.7, bodyPaint(fur, (x, y) => {
        if (fur.pattern === "stripes") return (y % 5 === 0 || y % 5 === 1) && (x < 21 || x > 35) ? 1 : 0;
        if (fur.pattern === "patches") return x > 33 && y > FLOOR - 14 ? 2 : x < 20 && y < FLOOR - 6 ? 1 : 0;
        return 0;
      }));
      if (fur.pattern !== "plain") layer.oval(28, FLOOR - 9, 6, 9, light);
      flatten(layer);
    });
    part((layer) => {
      layer.oval(24, FLOOR - 1.5, 3.4, 2.6, light);
      layer.oval(32, FLOOR - 1.5, 3.4, 2.6, light);
      flatten(layer);
    });
    cat.stamp(head(fur, pose, frame % 34 < 2), 14, 1);
    return cat;
  }

  const breath = pose === "asleep" && frame % 20 < 10 ? 1 : 0;
  part((layer) => {
    layer.oval(34, FLOOR - 7, 17.5, 11.7 + breath, bodyPaint(fur, (x, y) => {
      if (fur.pattern === "stripes") return y < FLOOR - 9 + ((x >> 2) % 2) * 2 && (x + (y >> 2)) % 7 < 3 ? 1 : 0;
      if (fur.pattern === "patches") return (x - 40) ** 2 + (y - 27) ** 2 < 52 ? 2 : (x - 27) ** 2 + (y - 25) ** 2 < 28 ? 1 : 0;
      return 0;
    }));
    if (pose === "cross") layer.oval(16, FLOOR - 4, 7, 7, hex(fur.base));
    flatten(layer);
  });
  if (pose === "asleep") {
    part((layer) => {
      tail(layer, curve(34, (t) => [50 - t * 24, FLOOR - 4 + Math.sin(t * Math.PI) * 1.6]), 2.4, fur);
      flatten(layer);
    });
    cat.stamp(head(fur, pose, false), 1, FLOOR - 24);
  } else {
    const flick = Math.sin(frame * 1.1) * 3;
    part((layer) => tail(layer, curve(28, (t) => [48 + Math.sin(t * 2.6) * 3 + flick * t * 0.6, FLOOR - 6 - t * 24]), 2.2, fur));
    part((layer) => {
      layer.oval(12, FLOOR - 1.5, 3.4, 2.4, light);
      layer.oval(21, FLOOR - 1.5, 3.4, 2.4, light);
      flatten(layer);
    });
    cat.stamp(head(fur, pose, false), 2, FLOOR - 30);
  }
  return cat;
}
