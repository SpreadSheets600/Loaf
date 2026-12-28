import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export const COATS = ["ginger", "tuxedo", "silver", "snow", "calico"] as const;
export const TREES = ["cherry", "maple", "lemon", "pine"] as const;
export const VIEWS = ["hills", "city", "sea"] as const;
export const WEATHERS = ["clear", "rain", "snow"] as const;
export const WALLS = ["pistachio", "sky", "blush", "butter"] as const;

export type Coat = (typeof COATS)[number];
export type TreeKind = (typeof TREES)[number];
export type View = (typeof VIEWS)[number];
export type Weather = (typeof WEATHERS)[number];
export type Wall = (typeof WALLS)[number];

export interface Look {
  companion: "cat" | "tree";
  coat: Coat;
  tree: TreeKind;
  view: View;
  weather: Weather;
  wall: Wall;
}

export interface Settings {
  subject: string;
  focusMinutes: number;
  breakMinutes: number;
  rounds: number;
  blockedApps: string[];
  blockedSites: string[];
  look: Look;
  sounds: boolean;
}

export interface Session {
  subject: string;
  focusMs: number;
  breakMs: number;
  rounds: number;
  round: number;
  phase: "focus" | "break";
  leftMs: number;
  strays: number;
}

export interface Day {
  focusMs: number;
  rounds: number;
  strays: number;
  subjects: Record<string, number>;
  apps: Record<string, number>;
}

export interface Snapshot {
  session: Session | null;
  settings: Settings;
  today: Day;
  upset: boolean;
  covering: string | null;
}

export interface History {
  today: string;
  days: Record<string, Day>;
  names: Record<string, string>;
}

export type Moment = { kind: "focus" | "break" | "done" } | { kind: "stray"; name: string };

export const state = () => invoke<Snapshot>("state");
export const history = () => invoke<History>("history");
export const save = (settings: Settings) => invoke<Snapshot>("save", { settings });
export const start = () => invoke("start");
export const skipBreak = () => invoke("skip_break");
export const giveUp = () => invoke("give_up");
export const openHome = () => invoke("open_home");
export const quit = () => invoke("quit");

export const onState = (act: (snapshot: Snapshot) => void) => listen<Snapshot>("state", (event) => act(event.payload));
export const onMoment = (act: (moment: Moment) => void) => listen<Moment>("moment", (event) => act(event.payload));
