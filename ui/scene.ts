import type { Look, Session, Snapshot, View, Weather } from "./api";
import { CAT_HEIGHT, CAT_WIDTH, type Pose, drawCat } from "./cat";
import { Pixels, dither, hex, mix, noise } from "./pixels";
import { TREE_HEIGHT, TREE_WIDTH, drawTree } from "./tree";

export interface Mood {
  phase: "idle" | "focus" | "break";
  progress: number;
  growth: number;
  upset: boolean;
}

export const FRAMES_PER_SECOND = 8;
const SILL = 9;
const FRAME = 4;

const SKIES: { at: number; top: string; middle: string; bottom: string; night: number }[] = [
  { at: 0, top: "#3c7fa8", middle: "#f0a868", bottom: "#ffd98a", night: 0.15 },
  { at: 0.12, top: "#2b5480", middle: "#dc7660", bottom: "#ffb868", night: 0.4 },
  { at: 0.28, top: "#132947", middle: "#234a68", bottom: "#4a7a86", night: 0.9 },
  { at: 0.5, top: "#0c1c36", middle: "#143352", bottom: "#235570", night: 1 },
  { at: 0.74, top: "#132947", middle: "#255070", bottom: "#4f8a96", night: 0.9 },
  { at: 0.88, top: "#38729a", middle: "#e8a08c", bottom: "#ffd29a", night: 0.35 },
  { at: 1, top: "#5fb4da", middle: "#ffdf9e", bottom: "#ffc27a", night: 0 },
];
const DAY = { top: "#62bfe4", middle: "#a4def0", bottom: "#e2f5e4", night: 0 };

export function moodOf({ session, today, upset }: Pick<Snapshot, "session" | "today" | "upset">): Mood {
  if (!session) return { phase: "idle", progress: 0, growth: today.rounds ? 1 : 0.06, upset: false };
  const progress = progressOf(session);
  const done = session.round - 1 + (session.phase === "focus" ? progress : 1);
  return { phase: session.phase, progress, growth: 0.04 + 0.96 * (done / session.rounds), upset };
}

export function progressOf(session: Session): number {
  const whole = session.phase === "focus" ? session.focusMs : session.breakMs;
  return whole ? 1 - session.leftMs / whole : 1;
}

function skyAt(mood: Mood) {
  if (mood.phase !== "focus") return { top: hex(DAY.top), middle: hex(DAY.middle), bottom: hex(DAY.bottom), night: 0 };
  const next = Math.max(1, SKIES.findIndex((sky) => sky.at >= mood.progress));
  const from = SKIES[next - 1]!;
  const to = SKIES[next]!;
  const t = (mood.progress - from.at) / (to.at - from.at);
  const blend = (key: "top" | "middle" | "bottom") => mix(hex(from[key]), hex(to[key]), t);
  return { top: blend("top"), middle: blend("middle"), bottom: blend("bottom"), night: from.night + (to.night - from.night) * t };
}

function paintSky(scene: Pixels, mood: Mood, weather: Weather, frame: number): number {
  const sky = skyAt(mood);
  const cloudy = weather === "clear" ? 0 : 0.4;
  const grey = mix(hex("#a9bcc4"), hex("#1d3042"), sky.night);
  const ground = scene.height - SILL;
  const steps = 11;
  const shades = Array.from({ length: steps + 1 }, (_, index) => {
    const t = index / steps;
    const colour = t < 0.6 ? mix(sky.top, sky.middle, t / 0.6) : mix(sky.middle, sky.bottom, (t - 0.6) / 0.4);
    return mix(colour, grey, cloudy);
  });
  for (let y = 0; y < ground; y++) {
    const level = (y / ground) * steps;
    for (let x = 0; x < scene.width; x++) {
      scene.set(x, y, shades[Math.floor(level) + (level % 1 > dither(x, y) ? 1 : 0)]!);
    }
  }

  if (weather === "clear") {
    const stars = Math.round(scene.width / 4);
    for (let index = 0; index < stars; index++) {
      if (noise(index + 71) > (sky.night - 0.35) * 1.6) continue;
      const x = Math.floor(noise(index) * scene.width);
      const y = Math.floor(noise(index + 500) * ground * 0.62);
      const bright = noise(index + 900) > 0.75;
      const dim = (frame + index * 13) % 40 < 4;
      scene.set(x, y, mix(scene.get(x, y), hex("#fff6d8"), dim ? 0.3 : bright ? 1 : 0.65));
      if (bright && !dim && index % 3 === 0) {
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
          scene.set(x + dx, y + dy, mix(scene.get(x + dx, y + dy), hex("#fff6d8"), 0.4));
        }
      }
    }
  }

  const arc = (t: number) => [FRAME + 8 + t * (scene.width - 2 * FRAME - 16), 15 + (1 - Math.sin(t * Math.PI)) * 30] as const;
  if (weather === "clear" && mood.phase === "focus" && mood.progress > 0.14 && mood.progress < 0.9) {
    const [x, y] = arc((mood.progress - 0.14) / 0.76);
    scene.oval(x, y, 6, 6, hex("#fff3cf"));
    scene.oval(x + 1, y + 1, 5, 5, hex("#f7e2ac"));
    scene.oval(x - 0.5, y - 0.5, 5, 5, hex("#fff3cf"));
    scene.rect(Math.round(x) - 3, Math.round(y) - 1, 2, 2, hex("#ecd292"));
    scene.rect(Math.round(x) + 2, Math.round(y) + 2, 1, 1, hex("#ecd292"));
    scene.rect(Math.round(x) + 1, Math.round(y) - 3, 1, 1, hex("#ecd292"));
  } else if (weather === "clear" && mood.phase !== "focus") {
    const x = scene.width * 0.8;
    scene.oval(x, 17, 7, 7, hex("#fff2ad"));
    scene.oval(x, 17, 5.6, 5.6, hex("#ffdc62"));
  }
  return sky.night;
}

function paintClouds(scene: Pixels, night: number, weather: Weather, frame: number) {
  const count = Math.ceil(scene.width / (weather === "clear" ? 70 : 34));
  const body = mix(hex(weather === "clear" ? "#ffffff" : "#dbe5e8"), hex("#2c4a63"), night * 0.92);
  const under = mix(hex(weather === "clear" ? "#d3edf3" : "#b4c4ca"), hex("#21394f"), night * 0.92);
  const span = scene.width + 50;
  for (let index = 0; index < count; index++) {
    const x = ((noise(index + 5) * span + index * 61 + frame * 0.06 * (1 + noise(index))) % span) - 25;
    const y = 10 + noise(index + 33) * 22;
    const size = 0.8 + noise(index + 8) * 0.5;
    scene.oval(x, y + 1.6, 12 * size, 2.6, under);
    scene.oval(x - 3, y - 1, 5 * size, 4 * size, body);
    scene.oval(x + 4, y - 0.4, 4.4 * size, 3 * size, body);
    scene.oval(x, y + 0.6, 11 * size, 2.2, body);
  }
}

function paintView(scene: Pixels, view: View, night: number, weather: Weather, frame: number) {
  const ground = scene.height - SILL;
  const dark = (colour: string, deep: string) => mix(hex(colour), hex(deep), night);
  const lamp = hex("#ffd978");
  const snowy = weather === "snow";

  if (view === "hills") {
    const far = dark(snowy ? "#cfe2e4" : "#8cc8a4", snowy ? "#3c5a72" : "#1f4456");
    const near = dark(snowy ? "#eef6f4" : "#5fae72", snowy ? "#55758a" : "#16363f");
    const edge = dark(snowy ? "#ffffff" : "#83c883", snowy ? "#6b8b9c" : "#1f4a4c");
    const farTop = (x: number) => ground - 25 - Math.sin(x / 17) * 5 - Math.sin(x / 7.3 + 1) * 1.5;
    const nearTop = (x: number) => ground - 13 - Math.sin(x / 23 + 2) * 5;
    for (let x = 0; x < scene.width; x++) {
      for (let y = Math.round(farTop(x)); y < ground; y++) scene.set(x, y, far);
    }
    const wood = dark("#3f8a68", "#102c37");
    for (let x = 5; x < scene.width; x += 9 + Math.floor(noise(x) * 13)) {
      const base = Math.round(nearTop(x)) + 1;
      const tall = 7 + Math.floor(noise(x + 2) * 5);
      for (let row = 0; row < tall; row++) scene.rect(x - Math.floor(row / 2.6), base - tall + row, 1 + 2 * Math.floor(row / 2.6), 1, snowy && row % 4 < 1 ? edge : wood);
    }
    for (let x = 0; x < scene.width; x++) {
      const top = Math.round(nearTop(x));
      for (let y = top; y < ground; y++) scene.set(x, y, y < top + 2 ? edge : near);
    }
    const x = Math.round(scene.width * 0.76);
    const base = Math.round(nearTop(x)) + 3;
    scene.rect(x - 5, base - 7, 11, 8, dark("#fff3dc", "#3e4f63"));
    for (let row = 0; row < 5; row++) scene.rect(x - 2 - row, base - 12 + row, 5 + row * 2, 1, dark(snowy ? "#ffffff" : "#d9573f", snowy ? "#8fa6b4" : "#5a3440"));
    scene.rect(x + 3, base - 14, 2, 4, dark("#a8564a", "#41303f"));
    scene.rect(x - 3, base - 5, 3, 3, night > 0.3 ? lamp : hex("#7cc4cf"));
    scene.rect(x + 2, base - 5, 2, 6, dark("#8a5a3c", "#2d2a38"));
  }

  if (view === "city") {
    for (const layer of [0, 1]) {
      const wall = layer ? dark("#5f93a6", "#132b40") : dark("#93c0c9", "#20445a");
      const lit = layer ? 0.45 : 0.3;
      let x = -4;
      let index = layer * 50;
      while (x < scene.width) {
        const wide = 11 + Math.floor(noise(index + 2) * 9);
        const tall = (layer ? 13 : 24) + Math.floor(noise(index + 7) * 17);
        const top = ground - tall;
        scene.rect(x, top, wide, tall, wall);
        if (snowy) scene.rect(x, top, wide, 1, dark("#ffffff", "#8aa3b3"));
        if (noise(index + 12) > 0.6) scene.rect(x + (wide >> 1), top - 5, 1, 5, wall);
        for (let wy = top + 3; wy < ground - 2; wy += 4) {
          for (let wx = x + 2; wx < x + wide - 2; wx += 4) {
            const on = noise(wx * 3.1 + wy * 7.7 + layer) < lit * (0.35 + night * 0.75) && night > 0.2;
            scene.rect(wx, wy, 2, 2, on ? lamp : mix(wall, night > 0.5 ? hex("#081626") : hex("#d8f0ee"), 0.35));
          }
        }
        x += wide + (layer ? 3 : 0);
        index++;
      }
    }
  }

  if (view === "sea") {
    const horizon = ground - 24;
    const water = dark("#3f9fc0", "#123a56");
    const deep = dark("#2b84a8", "#0d2a44");
    const glint = dark("#c9f0ee", "#6fa6b4");
    for (let y = horizon; y < ground; y++) {
      const depth = (y - horizon) / 24;
      for (let x = 0; x < scene.width; x++) scene.set(x, y, depth > dither(x, y) ? deep : water);
    }
    for (let index = 0; index < scene.width / 5; index++) {
      const y = horizon + 2 + Math.floor(noise(index + 3) * 21);
      const x = (noise(index) * scene.width + Math.sin(frame / 10 + index) * 3 + scene.width) % scene.width;
      if ((frame + index * 7) % 30 < 20) scene.rect(Math.round(x), y, 2 + Math.floor((y - horizon) / 6), 1, glint);
    }
    const x = Math.round(scene.width * 0.8);
    scene.oval(x, horizon + 3, 13, 5, dark(snowy ? "#e8f1f0" : "#6fa678", "#1b3b42"));
    scene.rect(x - 14, horizon + 4, 29, 6, water);
    scene.rect(x - 2, horizon - 17, 5, 16, dark("#fff6e6", "#8495a5"));
    scene.rect(x - 2, horizon - 12, 5, 3, dark("#e05a45", "#7b3a44"));
    scene.rect(x - 2, horizon - 6, 5, 3, dark("#e05a45", "#7b3a44"));
    scene.rect(x - 3, horizon - 18, 7, 1, dark("#31505c", "#0d2230"));
    scene.rect(x - 1, horizon - 21, 3, 3, night > 0.3 && frame % 24 < 14 ? lamp : dark("#d8f0ee", "#4a6474"));
    scene.rect(x - 2, horizon - 22, 5, 1, dark("#e05a45", "#7b3a44"));
    const boat = Math.round(((frame * 0.05) % (scene.width + 30)) - 15);
    const bob = Math.round(Math.sin(frame / 8));
    scene.rows(boat, horizon + 3 + bob, ["....w...", "....ww..", "...wwww.", "...wwwww", "....m...", "bbbbbbbb", ".bbbbbb."], {
      w: dark("#ffffff", "#9db2bd"), m: hex("#4a3029"), b: dark("#c4573f", "#4b2b38"),
    });
  }
}

function paintWeather(scene: Pixels, weather: Weather, night: number, frame: number) {
  const ground = scene.height - SILL;
  const count = Math.round(scene.width / (weather === "rain" ? 2.6 : 3.4));
  for (let index = 0; index < count; index++) {
    if (weather === "rain") {
      const y = (noise(index + 4) * ground + frame * (4 + noise(index) * 2)) % ground;
      const x = noise(index + 60) * scene.width - y * 0.2;
      const drop = mix(hex("#eaf8fb"), hex("#6f9db3"), night);
      for (let part = 0; part < 4; part++) scene.set(x - part * 0.25, y + part, mix(scene.get(Math.round(x), Math.round(y) + part) || drop, drop, 0.75));
    } else if (weather === "snow") {
      const speed = 0.35 + noise(index) * 0.45;
      const y = (noise(index + 4) * ground + frame * speed) % ground;
      const x = (noise(index + 60) * scene.width + Math.sin(frame / 14 + index) * 4 + scene.width) % scene.width;
      scene.rect(Math.round(x), Math.round(y), index % 4 ? 1 : 2, index % 4 ? 1 : 2, mix(hex("#ffffff"), hex("#b9cfda"), night * 0.6));
    }
  }
}

function paintFrame(scene: Pixels, panes: number) {
  const { width, height } = scene;
  const wood = hex("#fff8e4");
  const shade = hex("#e3cfa2");
  const line = hex("#6d4a2f");
  const ground = height - SILL;
  scene.rect(0, 0, width, FRAME, wood);
  scene.rect(0, FRAME - 1, width, 1, shade);
  scene.rect(0, 0, FRAME, ground, wood);
  scene.rect(width - FRAME, 0, FRAME, ground, wood);
  scene.rect(FRAME - 1, FRAME, 1, ground - FRAME, shade);
  scene.rect(width - FRAME, FRAME, 1, ground - FRAME, shade);
  for (let pane = 1; pane < panes; pane++) {
    const x = Math.round((width / panes) * pane) - 2;
    scene.rect(x, FRAME, 4, ground - FRAME, wood);
    scene.rect(x + 3, FRAME, 1, ground - FRAME, shade);
  }
  scene.rect(0, ground, width, SILL, hex("#e2ab62"));
  scene.rect(0, ground, width, 2, hex("#f8cf8c"));
  scene.rect(0, ground + 5, width, 1, hex("#cc9149"));
  scene.rect(0, height - 2, width, 2, hex("#a76b35"));
  for (let x = 6; x < width; x += 31) scene.rect(x, ground + 3, 9, 1, hex("#cf9750"));
  scene.rect(0, ground - 1, width, 1, line);
}

function shadow(scene: Pixels, x: number, y: number, wide: number) {
  for (let step = 0; step < wide; step++) scene.set(x + step, y, hex("#c4873f"));
  for (let step = 2; step < wide - 2; step++) scene.set(x + step, y + 1, hex("#d79b52"));
}

function paintMug(scene: Pixels, x: number, floor: number, frame: number) {
  const mug = new Pixels(14, 12);
  mug.rect(1, 2, 8, 8, hex("#e8604a"));
  mug.rect(1, 2, 2, 8, hex("#ff8d6f"));
  mug.rect(1, 2, 8, 1, hex("#6d3a2a"));
  mug.rect(4, 5, 3, 2, hex("#fff1c9"));
  mug.rows(9, 4, ["aa", ".a", "aa"], { a: hex("#c94a38") });
  mug.outline(hex("#4d1d1b"));
  scene.stamp(mug, x, floor - 10);
  for (let puff = 0; puff < 3; puff++) {
    const time = (frame * 0.5 + puff * 5) % 15;
    if (time < 12) scene.set(x + 4 + puff + Math.sin(time / 2 + puff) * 1.4, floor - 11 - time, hex("#ffffff"));
  }
}

function paintBooks(scene: Pixels, x: number, floor: number) {
  const books = new Pixels(28, 18);
  books.rect(1, 12, 25, 4, hex("#3f8f8a"));
  books.rect(23, 13, 3, 2, hex("#fff6e0"));
  books.rect(3, 7, 21, 4, hex("#f2bd4b"));
  books.rect(5, 8, 2, 2, hex("#c98a25"));
  books.rect(2, 2, 19, 4, hex("#d9573f"));
  books.rect(18, 3, 3, 2, hex("#fff6e0"));
  books.rect(1, 6, 25, 1, hex("#3b2330"));
  books.rect(1, 11, 25, 1, hex("#3b2330"));
  books.outline(hex("#3b2330"));
  scene.stamp(books, x, floor - 16);
}

const BANG = [".bbbbbbb.", "bwwwwwwwb", "bwwwrwwwb", "bwwwrwwwb", "bwwwrwwwb", "bwwwwwwwb", "bwwwrwwwb", "bwwwwwwwb", ".bbwbbbb.", "..bwb....", "..bb....."];

function paintCompanion(scene: Pixels, look: Look, mood: Mood, middle: number, floor: number, frame: number) {
  if (look.companion === "tree") {
    shadow(scene, middle - 13, floor + 1, 27);
    scene.stamp(drawTree(look.tree, mood.growth, frame, mood.upset), middle - TREE_WIDTH / 2, floor - TREE_HEIGHT + 3);
    if (mood.upset) scene.rows(middle + 20, floor - 52, BANG, { b: hex("#3b2330"), w: hex("#ffffff"), r: hex("#d8432e") });
    return;
  }
  const pose: Pose = mood.upset ? "cross" : mood.phase === "focus" ? "asleep" : "sitting";
  const left = middle - CAT_WIDTH / 2;
  shadow(scene, left + (pose === "sitting" ? 14 : 4), floor + 1, pose === "sitting" ? 30 : 48);
  scene.stamp(drawCat(look.coat, pose, frame), left, floor - CAT_HEIGHT + 3);
  if (pose === "cross") scene.rows(left + 30, floor - 50, BANG, { b: hex("#3b2330"), w: hex("#ffffff"), r: hex("#d8432e") });
  if (pose === "asleep") {
    for (let index = 0; index < 3; index++) {
      const time = (frame * 0.7 + index * 16) % 48;
      const size = time < 16 ? ["zz", "zz"] : time < 32 ? ["zzz", ".z.", "zzz"] : ["zzzz", "..z.", ".z..", "zzzz"];
      if (time < 44) scene.rows(left + 24 + Math.round(time * 0.35 + Math.sin(time / 5) * 2), floor - 26 - Math.round(time * 0.6), size, { z: hex("#ffffff") });
    }
  }
}

export function drawScene(width: number, height: number, look: Look, mood: Mood, frame: number, panes = 1): Pixels {
  const scene = new Pixels(width, height);
  const night = paintSky(scene, mood, look.weather, frame);
  paintClouds(scene, night, look.weather, frame);
  paintView(scene, look.view, night, look.weather, frame);
  paintWeather(scene, look.weather, night, frame);
  paintFrame(scene, panes);
  const floor = height - SILL + 1;
  const middle = Math.round(width / 2);
  shadow(scene, middle - 56, floor + 1, 28);
  paintBooks(scene, middle - 57, floor);
  shadow(scene, middle + 37, floor + 1, 11);
  paintMug(scene, middle + 36, floor, frame);
  paintCompanion(scene, look, mood, middle + (look.companion === "cat" ? 4 : 2), floor, frame);
  return scene;
}

export function drawView(look: Look, width: number, height: number): Pixels {
  const scene = new Pixels(width, height + SILL);
  const mood: Mood = { phase: "focus", progress: 0.08, growth: 0, upset: false };
  const night = paintSky(scene, mood, look.weather, 0);
  paintClouds(scene, night, look.weather, 0);
  paintView(scene, look.view, night, look.weather, 0);
  paintWeather(scene, look.weather, night, 0);
  const cut = new Pixels(width, height);
  cut.stamp(scene, 0, 0);
  return cut;
}

export function animate(draw: (frame: number) => void): void {
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  let frame = 0;
  draw(frame);
  setInterval(() => {
    if (document.hidden) return;
    if (!still.matches) frame++;
    draw(frame);
  }, 1000 / FRAMES_PER_SECOND);
}
