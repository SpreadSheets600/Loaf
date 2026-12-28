export type Colour = number;

const parsed = new Map<string, Colour>();

export function hex(text: string): Colour {
  let colour = parsed.get(text);
  if (colour === undefined) {
    const value = parseInt(text.slice(1), 16);
    colour = rgb(value >> 16, (value >> 8) & 255, value & 255);
    parsed.set(text, colour);
  }
  return colour;
}

export function rgb(r: number, g: number, b: number): Colour {
  return ((255 << 24) | (b << 16) | (g << 8) | r) >>> 0;
}

export function mix(a: Colour, b: Colour, amount: number): Colour {
  const t = Math.min(1, Math.max(0, amount));
  const channel = (shift: number) => {
    const from = (a >>> shift) & 255;
    return Math.round(from + (((b >>> shift) & 255) - from) * t);
  };
  return rgb(channel(0), channel(8), channel(16));
}

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

export function dither(x: number, y: number): number {
  return (BAYER[(y & 3) * 4 + (x & 3)]! + 0.5) / 16;
}

export function noise(seed: number): number {
  const value = Math.sin(seed * 127.1 + 11.7) * 43758.5453;
  return value - Math.floor(value);
}

export class Pixels {
  readonly data: Uint32Array;

  constructor(readonly width: number, readonly height: number) {
    this.data = new Uint32Array(width * height);
  }

  set(x: number, y: number, colour: Colour) {
    x = Math.round(x);
    y = Math.round(y);
    if (x < 0 || y < 0 || x >= this.width || y >= this.height) return;
    this.data[y * this.width + x] = colour;
  }

  get(x: number, y: number): Colour {
    if (x < 0 || y < 0 || x >= this.width || y >= this.height) return 0;
    return this.data[y * this.width + x]!;
  }

  rect(x: number, y: number, width: number, height: number, colour: Colour) {
    for (let row = 0; row < height; row++) {
      for (let column = 0; column < width; column++) this.set(x + column, y + row, colour);
    }
  }

  oval(cx: number, cy: number, rx: number, ry: number, colour: Colour | ((x: number, y: number) => Colour), power = 2) {
    for (let y = Math.ceil(cy - ry); y <= cy + ry; y++) {
      for (let x = Math.ceil(cx - rx); x <= cx + rx; x++) {
        if (Math.abs((x - cx) / rx) ** power + Math.abs((y - cy) / ry) ** power > 1) continue;
        this.set(x, y, typeof colour === "function" ? colour(x, y) : colour);
      }
    }
  }

  rows(x: number, y: number, art: string[], colours: Record<string, Colour>, flip = false) {
    art.forEach((row, dy) => {
      [...row].forEach((key, dx) => {
        const colour = colours[key];
        if (colour !== undefined) this.set(x + (flip ? row.length - 1 - dx : dx), y + dy, colour);
      });
    });
  }

  outline(colour: Colour) {
    const before = this.data.slice();
    const at = (x: number, y: number) =>
      x < 0 || y < 0 || x >= this.width || y >= this.height ? 0 : before[y * this.width + x]!;
    for (let y = 0; y < this.height; y++) {
      for (let x = 0; x < this.width; x++) {
        if (at(x, y)) continue;
        if (at(x - 1, y) || at(x + 1, y) || at(x, y - 1) || at(x, y + 1)) this.set(x, y, colour);
      }
    }
  }

  stamp(other: Pixels, left: number, top: number) {
    for (let y = 0; y < other.height; y++) {
      for (let x = 0; x < other.width; x++) {
        const colour = other.get(x, y);
        if (colour) this.set(left + x, top + y, colour);
      }
    }
  }

  show(canvas: HTMLCanvasElement) {
    if (canvas.width !== this.width) canvas.width = this.width;
    if (canvas.height !== this.height) canvas.height = this.height;
    const image = new ImageData(new Uint8ClampedArray(this.data.buffer as ArrayBuffer), this.width, this.height);
    canvas.getContext("2d")!.putImageData(image, 0, 0);
  }
}
