import { getCurrentWindow } from "@tauri-apps/api/window";
import * as api from "./api";
import type { History, Look, Settings, Snapshot } from "./api";
import { drawCat } from "./cat";
import { byId, el, paintIcon, paintIcons, showTime } from "./dom";
import type { Pixels } from "./pixels";
import { animate, drawScene, drawView, moodOf } from "./scene";
import { drawTree } from "./tree";
import { appName, at, clock, count, duration, lastDays, sessionLeft, streak, total } from "./words";

const TABS = ["focus", "stats", "blocked", "look"] as const;
type Tab = (typeof TABS)[number];
const HOLD_SECONDS = 30;
const SCALE = 3;

const scene = byId<HTMLCanvasElement>("scene");
const panel = byId("panel");
let now: Snapshot = await api.state();
let past: History = await api.history();
let tab: Tab = "focus";
let hidden = false;

async function change(settings: Partial<Settings>) {
  now = await api.save({ ...now.settings, ...settings });
  render();
}

function picture(pixels: Pixels, scale: number): HTMLCanvasElement {
  const canvas = el("canvas", { ariaHidden: "true", vars: { wide: `${pixels.width * scale}px` } });
  pixels.show(canvas);
  return canvas;
}

function stepper(name: string, key: "focusMinutes" | "breakMinutes" | "rounds", step: number, least: number, most: number, unit: string) {
  const value = now.settings[key];
  const button = (icon: "minus" | "plus", to: number) => {
    const canvas = el("canvas", { ariaHidden: "true" });
    paintIcon(canvas, icon, "#3b2330");
    return el(
      "button",
      { className: "icon", disabled: to < least || to > most, data: { key: `${key}-${icon}` }, aria: { label: `${icon === "plus" ? "More" : "Less"}: ${name}` }, onclick: () => change({ [key]: to }) },
      canvas,
    );
  };
  return el(
    "div",
    { className: "stepper", role: "group", aria: { label: name } },
    el("span", { className: "name" }, name),
    button("minus", value - step),
    el("output", {}, el("b", {}, String(value)), ` ${unit}`),
    button("plus", value + step),
  );
}

function holdButton() {
  const label = el("span", {}, `Hold for ${HOLD_SECONDS} seconds to give up`);
  const button = el("button", { className: "hold", data: { key: "hold" } }, label);
  let timer: ReturnType<typeof setInterval> | undefined;
  const release = () => {
    clearInterval(timer);
    timer = undefined;
    button.style.setProperty("--held", "0");
    label.textContent = `Hold for ${HOLD_SECONDS} seconds to give up`;
  };
  const press = () => {
    if (timer) return;
    const since = performance.now();
    timer = setInterval(() => {
      const held = (performance.now() - since) / 1000;
      button.style.setProperty("--held", String(held / HOLD_SECONDS));
      label.textContent = `Keep holding, ${Math.ceil(HOLD_SECONDS - held)}`;
      if (!button.isConnected) return release();
      if (held < HOLD_SECONDS) return;
      release();
      api.giveUp();
    }, 100);
  };
  button.onpointerdown = (event) => {
    button.setPointerCapture(event.pointerId);
    press();
  };
  button.onkeydown = (event) => {
    if (event.key === " " || event.key === "Enter") press();
  };
  button.onpointerup = button.onpointercancel = button.onkeyup = button.onblur = release;
  return button;
}

function focusPanel(): Node[] {
  const { session, settings } = now;
  if (session) {
    const lines = [el("p", { className: "round" }, `${session.subject || "Focus"}, round ${session.round} of ${session.rounds}`)];
    if (session.phase === "break") lines[0]!.textContent = `Break. Round ${session.round + 1} of ${session.rounds} is next.`;
    const actions = el("div", { className: "actions" });
    if (session.phase === "break") {
      actions.append(el("button", { className: "press", data: { key: "skip" }, onclick: () => api.skipBreak() }, `Start round ${session.round + 1}`));
    }
    actions.append(holdButton());
    return [
      el(
        "section",
        { className: "running" },
        el("div", { id: "time", className: "time", role: "timer" }),
        ...lines,
        el("p", { id: "ends", className: "quiet" }),
        actions,
      ),
    ];
  }

  const subject = el("input", {
    id: "subject",
    type: "text",
    value: settings.subject,
    maxLength: 60,
    placeholder: "Physics, chapter 4",
    autocomplete: "off",
    data: { key: "subject" },
    onchange: () => change({ subject: subject.value }),
  });
  subject.setAttribute("list", "subjects");
  const known = [...new Set(Object.values(past.days).flatMap((day) => Object.keys(day.subjects)))];
  const whole = settings.rounds * settings.focusMinutes + (settings.rounds - 1) * settings.breakMinutes;
  return [
    el(
      "form",
      {
        className: "plan",
        onsubmit: async (event: Event) => {
          event.preventDefault();
          await change({ subject: subject.value });
          await api.start();
        },
      },
      el("label", { htmlFor: "subject" }, "What are you studying?"),
      subject,
      el("datalist", { id: "subjects" }, ...known.map((name) => el("option", { value: name }))),
      el(
        "div",
        { className: "steppers" },
        stepper("Focus", "focusMinutes", 5, 5, 180, "min"),
        stepper("Break", "breakMinutes", 5, 0, 60, "min"),
        stepper("Rounds", "rounds", 1, 1, 8, settings.rounds === 1 ? "round" : "rounds"),
      ),
      el("button", { className: "press big", type: "submit", data: { key: "start" } }, "Start studying"),
      el(
        "p",
        { className: "quiet" },
        `${duration(whole * 60_000)} in all, until ${at(whole * 60_000)}. ${count(settings.blockedApps.length, "app")} and ${count(settings.blockedSites.length, "site")} stay shut while you focus, and there is no pause.`,
      ),
    ),
  ];
}

function ranking(title: string, rows: [string, number][], empty: string) {
  const most = rows[0]?.[1] ?? 1;
  const list = el("ol", { className: "ranking" });
  for (const [name, ms] of rows.slice(0, 8)) {
    list.append(el("li", {}, el("span", { className: "name", title: name }, name), el("span", {}, duration(ms)), el("i", { ariaHidden: "true", vars: { part: String(ms / most) } })));
  }
  return el("section", {}, el("h2", {}, title), rows.length ? list : el("p", { className: "quiet" }, empty));
}

function statsPanel(): Node[] {
  const week = lastDays(past.today, 7);
  const days = week.flatMap((day) => past.days[day] ?? []);
  const today = past.days[past.today];
  const length = streak(past.days, past.today);
  const figure = (value: string, words: string) => el("div", {}, el("b", {}, value), el("span", {}, words));
  const most = Math.max(...week.map((day) => past.days[day]?.focusMs ?? 0), 1);
  const chart = el("ol", { className: "week" });
  for (const name of week) {
    const day = past.days[name];
    const ms = day?.focusMs ?? 0;
    const weekday = new Date(`${name}T12:00:00`).toLocaleDateString([], { weekday: "short" });
    const more = `${count(day?.rounds ?? 0, "round")} finished, distracted ${count(day?.strays ?? 0, "time")}`;
    chart.append(
      el(
        "li",
        { className: name === past.today ? "today" : "", tabIndex: 0, data: { more }, aria: { label: `${weekday}: ${duration(ms)}, ${more}` } },
        el("span", { className: "amount" }, ms >= 60_000 ? duration(ms) : ""),
        el("i", { vars: { part: String(ms / most) } }),
        el("span", {}, name === past.today ? "Today" : weekday),
      ),
    );
  }
  const apps = total(days, "apps").map(([exe, ms]): [string, number] => [appName(exe, past.names), ms]);
  const subjects = total(days, "subjects").map(([name, ms]): [string, number] => [name || "No subject", ms]);
  return [
    el(
      "div",
      { className: "figures" },
      figure(duration(today?.focusMs ?? 0), "focused today"),
      figure(count(length, "day"), "in a row"),
      figure(count(today?.strays ?? 0, "time"), "distracted today"),
    ),
    el("section", {}, el("h2", {}, "Focus, last 7 days"), chart),
    el(
      "div",
      { className: "pair" },
      ranking("Subjects, last 7 days", subjects, "Finish a round and its subject shows up here."),
      ranking("Apps, last 7 days", apps, "Loaf counts the app in front while it is open. Nothing leaves this computer."),
    ),
  ];
}

function adder(label: string, placeholder: string, key: string, add: (value: string) => void) {
  const input = el("input", { type: "text", placeholder, maxLength: 80, autocomplete: "off", aria: { label }, data: { key } });
  return el(
    "form",
    {
      className: "adder",
      onsubmit: (event: Event) => {
        event.preventDefault();
        if (input.value.trim()) add(input.value.trim());
      },
    },
    input,
    el("button", { className: "press small" }, "Block"),
  );
}

function blockedPanel(): Node[] {
  const { session, settings } = now;
  const locked = session !== null;
  const { blockedApps, blockedSites } = settings;
  const others = Object.keys(past.names).filter((exe) => !blockedApps.includes(exe));
  const byName = (a: string, b: string) => appName(a, past.names).localeCompare(appName(b, past.names));
  const row = (exe: string, blocked: boolean) =>
    el(
      "label",
      { className: "row" },
      el("input", {
        type: "checkbox",
        checked: blocked,
        disabled: locked,
        data: { key: `app-${exe}` },
        onchange: () => change({ blockedApps: blocked ? blockedApps.filter((app) => app !== exe) : [...blockedApps, exe] }),
      }),
      el("span", { className: "name" }, appName(exe, past.names)),
      el("span", { className: "quiet" }, exe),
    );
  const site = (name: string) => {
    const remove = el("canvas", { ariaHidden: "true" });
    paintIcon(remove, "close", "#3b2330");
    return el(
      "li",
      { className: "row" },
      el("span", { className: "name" }, name),
      el("button", { className: "icon", disabled: locked, title: `Unblock ${name}`, aria: { label: `Unblock ${name}` }, data: { key: `site-${name}` }, onclick: () => change({ blockedSites: blockedSites.filter((other) => other !== name) }) }, remove),
    );
  };
  const nodes: Node[] = [];
  if (locked) nodes.push(el("p", { className: "locked" }, "Locked until this session ends."));
  nodes.push(
    el(
      "div",
      { className: "pair" },
      el(
        "section",
        {},
        el("h2", {}, "Apps"),
        el("p", { className: "quiet" }, "Minimised the moment they open. Apps you use turn up in this list."),
        ...(locked ? [] : [adder("Program to block", "spotify.exe", "add-app", (value) => change({ blockedApps: [...blockedApps, value] }))]),
        el("div", { className: "rows" }, ...[...blockedApps].sort(byName).map((exe) => row(exe, true)), ...others.sort(byName).map((exe) => row(exe, false))),
      ),
      el(
        "section",
        {},
        el("h2", {}, "Sites"),
        el("p", { className: "quiet" }, "Covered when a browser tab has one of these in its title."),
        ...(locked ? [] : [adder("Site to block", "Pinterest", "add-site", (value) => change({ blockedSites: [...blockedSites, value] }))]),
        el("ul", { className: "rows" }, ...blockedSites.map(site)),
      ),
    ),
  );
  return nodes;
}

const NAMES: Record<string, string> = {
  cat: "Cat", tree: "Tree", ginger: "Ginger", tuxedo: "Tuxedo", silver: "Silver", snow: "Snow", calico: "Calico",
  cherry: "Cherry", maple: "Maple", lemon: "Lemon", pine: "Pine", hills: "Hills", city: "City", sea: "Sea",
  clear: "Clear", rain: "Rain", pistachio: "Pistachio", sky: "Sky", blush: "Blush", butter: "Butter",
};

function lookPanel(): Node[] {
  const { look, sounds } = now.settings;
  const choice = <K extends keyof Look>(title: string, key: K, options: readonly Look[K][], preview: (option: Look[K]) => Node) =>
    el(
      "fieldset",
      {},
      el("legend", {}, title),
      ...options.map((option) =>
        el(
          "label",
          { className: "swatch" },
          el("input", { type: "radio", name: key, checked: look[key] === option, data: { key: `${key}-${option}` }, onchange: () => change({ look: { ...look, [key]: option } }) }),
          preview(option),
          el("span", {}, NAMES[option]!),
        ),
      ),
    );
  return [
    choice("Companion", "companion", ["cat", "tree"], (option) => picture(option === "cat" ? drawCat(look.coat, "sitting", 5) : drawTree(look.tree, 1, 0, false), 2)),
    look.companion === "cat"
      ? choice("Coat", "coat", api.COATS, (coat) => picture(drawCat(coat, "asleep", 0), 2))
      : choice("Kind", "tree", api.TREES, (tree) => picture(drawTree(tree, 1, 0, false), 2)),
    choice("View", "view", api.VIEWS, (view) => picture(drawView({ ...look, view }, 56, 40), 2)),
    choice("Weather", "weather", api.WEATHERS, (weather) => picture(drawView({ ...look, weather }, 56, 40), 2)),
    choice("Wall", "wall", api.WALLS, (wall) => el("span", { className: "paint", data: { wall } })),
    el(
      "label",
      { className: "row toggle" },
      el("input", { type: "checkbox", checked: sounds, data: { key: "sounds" }, onchange: () => change({ sounds: !sounds }) }),
      el("span", { className: "name" }, "Play a tune when a round starts or ends, and when you stray"),
    ),
  ];
}

function render() {
  document.body.dataset.wall = now.settings.look.wall;
  document.body.dataset.phase = now.session?.phase ?? "idle";
  for (const name of TABS) {
    const button = byId(`tab-${name}`);
    button.ariaSelected = String(name === tab);
    button.tabIndex = name === tab ? 0 : -1;
  }
  const focused = (document.activeElement as HTMLElement | null)?.dataset.key;
  const scrolled = panel.scrollTop;
  const views = { focus: focusPanel, stats: statsPanel, blocked: blockedPanel, look: lookPanel };
  panel.replaceChildren(...views[tab]());
  panel.setAttribute("aria-labelledby", `tab-${tab}`);
  panel.scrollTop = scrolled;
  if (focused) panel.querySelector<HTMLElement>(`[data-key="${CSS.escape(focused)}"]`)?.focus();
  tickTime();
}

function tickTime() {
  const { session } = now;
  if (!session || tab !== "focus") return;
  showTime(byId("time"), clock(session.leftMs));
  const last = session.round === session.rounds;
  const end = at(sessionLeft(session));
  byId("ends").textContent = session.phase === "break" ? `All done at ${end}.` : last ? `Last round. All done at ${end}.` : `Break at ${at(session.leftMs)}, all done at ${end}.`;
}

async function open(next: Tab) {
  tab = next;
  past = await api.history();
  panel.scrollTop = 0;
  render();
}

for (const [index, name] of TABS.entries()) {
  const button = byId(`tab-${name}`);
  button.onclick = () => open(name);
  button.onkeydown = async (event) => {
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    const next = TABS[(index + step + TABS.length) % TABS.length]!;
    await open(next);
    byId(`tab-${next}`).focus();
  };
}

const own = getCurrentWindow();
byId("minimise").onclick = () => own.minimize();
byId("close").onclick = () => own.close();
document.querySelector<HTMLElement>(".bar")!.onmousedown = scene.onmousedown = (event) => {
  if (event.button === 0 && !(event.target as Element).closest("button")) own.startDragging();
};
document.addEventListener("contextmenu", (event) => event.preventDefault());

paintIcons(document, "#3b2330");
render();
animate((frame) => {
  if (hidden) return;
  const width = Math.ceil(innerWidth / SCALE);
  drawScene(width, 84, now.settings.look, moodOf(now), frame, width < 200 ? 1 : width < 520 ? 3 : 5).show(scene);
  scene.style.width = `${width * SCALE}px`;
});

const shape = ({ session, settings }: Snapshot) => JSON.stringify([session?.phase, session?.round, settings]);
await api.onState((snapshot) => {
  const changed = shape(snapshot) !== shape(now);
  now = snapshot;
  if (changed) render();
  else tickTime();
});
await own.onFocusChanged(async ({ payload: focused }) => {
  hidden = !(await own.isVisible());
  if (!focused || hidden || document.activeElement instanceof HTMLInputElement) return;
  past = await api.history();
  if (tab === "stats" || tab === "blocked") render();
});
