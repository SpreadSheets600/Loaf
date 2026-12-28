import { type Snapshot, onState, state } from "./api";
import { drawCat } from "./cat";
import { byId } from "./dom";
import { animate, moodOf } from "./scene";
import { drawTree } from "./tree";
import { at } from "./words";

let now: Snapshot = await state();

function show() {
  document.body.dataset.wall = now.settings.look.wall;
  if (!now.session || !now.covering) return;
  byId("title").textContent = `${now.covering} can wait`;
  byId("until").textContent = `It opens again at ${at(now.session.leftMs)}. Close it, or switch to another tab or window.`;
}

show();
await onState((snapshot) => {
  now = snapshot;
  show();
});
animate((frame) => {
  if (!now.covering) return;
  const { look } = now.settings;
  const companion = look.companion === "cat" ? drawCat(look.coat, "cross", frame) : drawTree(look.tree, Math.max(0.5, moodOf(now).growth), frame, true);
  companion.show(byId<HTMLCanvasElement>("companion"));
});
document.addEventListener("contextmenu", (event) => event.preventDefault());
