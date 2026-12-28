import { getCurrentWindow } from "@tauri-apps/api/window";
import { type Snapshot, onMoment, onState, openHome, quit, skipBreak, start, state } from "./api";
import { byId, el, paintIcons, showTime } from "./dom";
import { animate, drawScene, moodOf, progressOf } from "./scene";
import { play } from "./sound";
import { clock, count, duration } from "./words";

const BLOCKS = 25;
const scene = byId<HTMLCanvasElement>("scene");
const go = byId<HTMLButtonElement>("go");
const blocks = Array.from({ length: BLOCKS }, () => el("i"));
byId("blocks").append(...blocks);
paintIcons(document, "#3b2330");

let now: Snapshot = await state();
let strayed = "";
let finished = "";

function text(id: string, words: string) {
  const element = byId(id);
  if (element.textContent !== words) element.textContent = words;
}

function show() {
  const { session, settings, upset } = now;
  document.body.dataset.phase = session?.phase ?? "idle";
  document.body.dataset.wall = settings.look.wall;
  document.body.classList.toggle("upset", upset);
  showTime(byId("time"), clock(session?.leftMs ?? settings.focusMinutes * 60_000));

  const subject = (session ?? settings).subject;
  if (!session) {
    text("label", finished || [subject, count(settings.rounds, "round")].filter(Boolean).join(", "));
  } else if (session.phase === "break") {
    text("label", `Break, then round ${session.round + 1} of ${session.rounds}`);
  } else {
    text("label", upset && strayed ? `${strayed} can wait` : subject || "Focus");
    text("detail", `Round ${session.round} of ${session.rounds}`);
  }
  text("go", session ? "Skip" : "Start");
  go.hidden = session?.phase === "focus";
  byId("detail").hidden = !go.hidden;
  byId("quit").hidden = session !== null;
  const filled = session ? Math.floor(progressOf(session) * BLOCKS) : 0;
  blocks.forEach((block, index) => block.classList.toggle("on", index < filled));
}

show();
animate((frame) => drawScene(136, 84, now.settings.look, moodOf(now), frame).show(scene));

await onState((snapshot) => {
  now = snapshot;
  show();
});
await onMoment((moment) => {
  if (now.settings.sounds) play(moment.kind);
  if (moment.kind === "stray") strayed = moment.name;
  if (moment.kind === "focus") finished = "";
  if (moment.kind === "done") finished = `${duration(now.today.focusMs)} today`;
  const said = {
    focus: "Focus has started",
    break: "Time for a break",
    done: "All rounds are done",
    stray: `${strayed} is blocked`,
  };
  byId("say").textContent = said[moment.kind];
  show();
});

go.onclick = () => (now.session ? skipBreak() : start());
byId("open").onclick = openHome;
byId("quit").onclick = quit;
document.addEventListener("mousedown", (event) => {
  if (event.button !== 0 || (event.target as Element).closest("button")) return;
  if (event.detail === 2) openHome();
  else getCurrentWindow().startDragging();
});
document.addEventListener("contextmenu", (event) => event.preventDefault());
