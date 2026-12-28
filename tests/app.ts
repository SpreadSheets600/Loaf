import { dlopen, FFIType } from "bun:ffi";
import { mkdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import type { History, Session, Snapshot } from "../ui/api";

const exe = resolve(process.argv[2] ?? "src-tauri/target/release/Loaf.exe");
const seen = resolve("seen");
const data = join(process.env.APPDATA!, "io.github.spreadsheets600.loaf");
const temp = join(process.env.RUNNER_TEMP!, "loaf-test");
const port = 9333;
const second = 1000;

if (!process.env.CI) throw new Error("This test deletes Loaf's data and closes Edge and Notepad. It is for CI only.");
rmSync(data, { recursive: true, force: true });
mkdirSync(seen, { recursive: true });
mkdirSync(temp, { recursive: true });

const { symbols: user32 } = dlopen("user32.dll", {
  FindWindowW: { args: [FFIType.ptr, FFIType.ptr], returns: FFIType.u64 },
  IsIconic: { args: [FFIType.u64], returns: FFIType.i32 },
  IsWindowVisible: { args: [FFIType.u64], returns: FFIType.i32 },
  mouse_event: { args: [FFIType.u32, FFIType.i32, FFIType.i32, FFIType.u32, FFIType.u64], returns: FFIType.void },
  ShowWindow: { args: [FFIType.u64, FFIType.i32], returns: FFIType.i32 },
});

const wide = (text: string) => Buffer.from(`${text}\0`, "utf16le");
const byTitle = (title: string) => user32.FindWindowW(null, wide(title));
const byClass = (name: string) => user32.FindWindowW(wide(name), null);
const isCovering = () => user32.IsWindowVisible(byTitle("Loaf is in the way")) !== 0;
const isMinimised = (window: bigint) => user32.IsIconic(window) !== 0;

async function until<T>(what: string, ask: () => T | Promise<T>, seconds = 20): Promise<NonNullable<T>> {
  const end = Date.now() + seconds * second;
  while (Date.now() < end) {
    const answer = await ask();
    if (answer) {
      console.log(`ok    ${what}`);
      return answer as NonNullable<T>;
    }
    await Bun.sleep(100);
  }
  await picture("failed");
  throw new Error(`Never happened: ${what}`);
}

function expect(what: string, holds: boolean) {
  if (!holds) throw new Error(`Not so: ${what}`);
  console.log(`ok    ${what}`);
}

async function picture(name: string) {
  const script = `
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    [System.Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save('${join(seen, `${name}.png`)}')`;
  await Bun.$`powershell -NoProfile -Command ${script}`.quiet();
}

class Page {
  private next = 0;
  private waiting = new Map<number, (message: any) => void>();

  private constructor(private socket: WebSocket) {
    socket.onmessage = ({ data }) => {
      const message = JSON.parse(data);
      this.waiting.get(message.id)?.(message);
      this.waiting.delete(message.id);
    };
  }

  static async of(name: string): Promise<Page> {
    const target = await until(`the window "${name}" answers`, async () => {
      const list = await fetch(`http://127.0.0.1:${port}/json/list`).then((answer) => answer.json(), () => []);
      return (list as { url: string; webSocketDebuggerUrl: string }[]).find(({ url }) => url.includes(`/${name}.html`));
    }, 60);
    const socket = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((done, fail) => {
      socket.onopen = done;
      socket.onerror = fail;
    });
    const page = new Page(socket);
    await until(`the page "${name}" has loaded`, () => page.run<boolean>(`document.readyState === "complete" && "__TAURI_INTERNALS__" in window`));
    return page;
  }

  send(method: string, params: object = {}): Promise<any> {
    const id = ++this.next;
    this.socket.send(JSON.stringify({ id, method, params }));
    return new Promise((done) => this.waiting.set(id, done));
  }

  async run<T>(expression: string): Promise<T> {
    const { result } = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (result.exceptionDetails) throw new Error(`${expression}: ${JSON.stringify(result.exceptionDetails)}`);
    return result.result.value;
  }

  ask<T>(command: string): Promise<T> {
    return this.run<T>(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)})`);
  }

  click(selector: string) {
    return this.run(`document.querySelector(${JSON.stringify(selector)}).click()`);
  }

  async hold(selector: string, seconds: number) {
    const place = await this.run<{ x: number; y: number }>(`(() => {
      const element = document.querySelector(${JSON.stringify(selector)});
      element.scrollIntoView({ block: "center" });
      const { x, y, width, height } = element.getBoundingClientRect();
      return { x: x + width / 2, y: y + height / 2 };
    })()`);
    const mouse = { ...place, button: "left", clickCount: 1 };
    await this.send("Input.dispatchMouseEvent", { ...mouse, type: "mousePressed" });
    await Bun.sleep(seconds * second);
    await this.send("Input.dispatchMouseEvent", { ...mouse, type: "mouseReleased" });
  }
}

const launch = () => Bun.spawn([exe]);

let loaf = launch();

async function meet() {
  const sill = await Page.of("sill");
  await until("the widget shows the time", () => sill.run<boolean>(`document.getElementById("time")?.textContent.length > 3`));
  return sill;
}

async function restart() {
  loaf = launch();
  return meet();
}

async function kill() {
  await Bun.$`taskkill /F /T /PID ${loaf.pid}`.quiet();
  await loaf.exited;
}

const file = join(data, "loaf.json");
const place = () => sill.run<{ x: number; y: number }>(`window.__TAURI_INTERNALS__.invoke("plugin:window|outer_position", { label: "sill" })`);
const session = async (page: Page) => (await page.ask<Snapshot>("state")).session;

let sill = await meet();
let home = await Page.of("home");
const roomIsOpen = () => home.run<boolean>(`window.__TAURI_INTERNALS__.invoke("plugin:window|is_visible", { label: "home" })`);
await until("Loaf opens its room the first time", () => roomIsOpen());
await Bun.sleep(second);
await picture("1-first-start");

await home.click("#tab-blocked");
await until("the drawer opens", () => home.run<boolean>(`!!document.querySelector('[data-key="add-app"]')`));
await home.run(`(() => {
  const input = document.querySelector('[data-key="add-app"]');
  input.value = "Notepad";
  input.form.requestSubmit();
})()`);
await until("a program someone types is blocked", async () =>
  (await home.ask<Snapshot>("state")).settings.blockedApps.includes("notepad.exe"));
await Bun.sleep(500);
await picture("2-blocked");

await sill.click("#go");
await until("a session of 50 minutes starts", async () => (await session(sill))?.focusMs === 50 * 60 * second);
await until("the room makes place", async () => !(await roomIsOpen()));

// What opens within the first tick counts as open before the session, and is no stray.
await Bun.sleep(second);
Bun.spawn(["notepad.exe"]);
const notepad = await until("Notepad opens", () => byClass("Notepad"));
await until("Notepad is minimised", () => isMinimised(notepad));
await until("the cat minds", async () => (await sill.ask<Snapshot>("state")).upset);
await picture("3-notepad-refused");
for (let again = 1; again <= 3; again++) {
  user32.ShowWindow(notepad, 9);
  await until(`Notepad is minimised again, ${again}`, () => isMinimised(notepad), 3);
}
await Bun.sleep(second);
expect("Notepad does not come back by itself", isMinimised(notepad));

const pages = { video: "Cats being cats - YouTube", lesson: "Thermodynamics, lesson 4" };
for (const [name, title] of Object.entries(pages)) {
  await Bun.write(join(temp, `${name}.html`), `<!doctype html><title>${title}</title><h1>${title}</h1>`);
}
const edge = (name: string) =>
  Bun.spawn([
    "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
    `--user-data-dir=${join(temp, "edge")}`,
    "--no-first-run",
    "--no-default-browser-check",
    join(temp, `${name}.html`),
  ]);
edge("lesson");
await Bun.sleep(8 * second);
expect("a page that is not blocked stays open", !isCovering());
edge("video");
await until("a blocked site is covered", isCovering);
await until("the cover says which", async () => (await sill.ask<Snapshot>("state")).covering === "YouTube");
await Bun.sleep(second);
await picture("4-site-covered");
edge("lesson");
await until("another tab takes the cover away", () => !isCovering());
await picture("5-other-tab");
await Bun.$`taskkill /F /IM msedge.exe`.quiet();

await sill.ask("quit");
await sill.ask("start");
await home.run(`window.__TAURI_INTERNALS__.invoke("save", { settings: {
  ...(${JSON.stringify((await sill.ask<Snapshot>("state")).settings)}), blockedApps: [], blockedSites: [] } })`);
await Bun.$`taskkill /IM Loaf.exe`.quiet().nothrow();
await Bun.sleep(2 * second);
const locked = await sill.ask<Snapshot>("state");
expect("a session cannot be quit, closed or started over", locked.session!.leftMs < 50 * 60 * second - 10 * second);
expect("what is blocked cannot change meanwhile", locked.settings.blockedApps.includes("notepad.exe"));
expect("strays are counted", locked.session!.strays >= 2 && locked.today.strays === locked.session!.strays);

await Bun.sleep(16 * second);
const placed = JSON.stringify(await place());
const before = (await session(sill))!.leftMs;
await kill();
sill = await restart();
expect("the widget is back in its place", JSON.stringify(await place()) === placed);
const after = (await session(sill))!.leftMs;
expect(`a killed session goes on where it was (${before} to ${after})`, after <= before + 16 * second && after > before - 30 * second);

await sill.click("#open");
home = await Page.of("home");
await until("the button to give up is there", () => home.run<boolean>(`!!document.querySelector(".hold")`));
await Bun.sleep(second);
await picture("6-room-at-night");
await home.hold(".hold", 5);
expect("five seconds are not enough to give up", (await session(sill)) !== null);
await home.hold(".hold", 31);
await until("thirty seconds are", async () => (await session(sill)) === null, 5);

await kill();
const stored = await Bun.file(file).json();
const short: Session = {
  subject: "Physics", focusMs: 6 * second, breakMs: 9 * second, rounds: 2, round: 1, phase: "focus", leftMs: 6 * second, strays: 0,
};
const { today } = await (async () => {
  await Bun.write(file, JSON.stringify({ ...stored, days: {}, session: short }));
  sill = await restart();
  return sill.ask<History>("history");
})();
user32.mouse_event(1, 5, 5, 0, 0);
await until("a break follows the first round", async () => (await session(sill))?.phase === "break");
user32.ShowWindow(notepad, 9);
await Bun.sleep(2 * second);
expect("Notepad may stay open in a break", !isMinimised(notepad));
await picture("7-break");
await until("the second round follows the break", async () => (await session(sill))?.round === 2);
await until("Notepad goes away with it", () => isMinimised(notepad), 3);
await until("the session ends", async () => (await session(sill)) === null);
const day = (await sill.ask<History>("history")).days[today]!;
expect(`twelve seconds are on the books (${JSON.stringify(day)})`, day.focusMs === 12 * second && day.rounds === 2);
expect("they belong to the subject", day.subjects["Physics"] === 12 * second);
expect("the app in front is counted", Object.keys(day.apps).length > 0);

home = await Page.of("home");
await sill.click("#open");
await home.click("#tab-stats");
await Bun.sleep(second);
await picture("8-stats");
await home.click("#tab-look");
await Bun.sleep(500);
await picture("9-look");
await home.click("#close");
await until("closing the room leaves the widget", async () => !(await roomIsOpen()));
await sill.click("#quit");
await until("Loaf quits when nothing runs", () => loaf.exitCode !== null);
expect("without an error", loaf.exitCode === 0);
await Bun.$`taskkill /F /IM notepad.exe`.quiet().nothrow();
process.exit(0);
