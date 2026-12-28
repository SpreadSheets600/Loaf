import type { Day, Session } from "./api";

const MINUTE = 60_000;

export function clock(ms: number): string {
  const seconds = Math.ceil(ms / 1000);
  const minutes = Math.floor(seconds / 60);
  return `${String(minutes).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

export function duration(ms: number): string {
  const minutes = Math.floor(ms / MINUTE);
  const hours = Math.floor(minutes / 60);
  if (!hours) return `${minutes} min`;
  return minutes % 60 ? `${hours} h ${minutes % 60} min` : `${hours} h`;
}

export function count(amount: number, one: string, many = `${one}s`): string {
  return `${amount} ${amount === 1 ? one : many}`;
}

export function at(ms: number): string {
  return new Date(Date.now() + ms).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
}

export function sessionLeft(session: Session): number {
  const after = session.rounds - session.round;
  const breaks = session.phase === "focus" ? after : Math.max(0, after - 1);
  return session.leftMs + after * session.focusMs + breaks * session.breakMs;
}

function shift(day: string, by: number): string {
  const date = new Date(`${day}T12:00:00Z`);
  date.setUTCDate(date.getUTCDate() + by);
  return date.toISOString().slice(0, 10);
}

export function lastDays(today: string, amount: number): string[] {
  return Array.from({ length: amount }, (_, index) => shift(today, index - amount + 1));
}

export function streak(days: Record<string, Day>, today: string): number {
  let day = days[today]?.rounds ? today : shift(today, -1);
  let length = 0;
  while (days[day]?.rounds) {
    length++;
    day = shift(day, -1);
  }
  return length;
}

export function total(days: Day[], key: "apps" | "subjects"): [string, number][] {
  const sums = new Map<string, number>();
  for (const day of days) {
    for (const [name, ms] of Object.entries(day[key])) sums.set(name, (sums.get(name) ?? 0) + ms);
  }
  return [...sums].filter(([, ms]) => ms >= MINUTE).sort((a, b) => b[1] - a[1]);
}

const KNOWN: Record<string, string> = {
  "epicgameslauncher.exe": "Epic Games Launcher",
  "steamwebhelper.exe": "Steam window",
  "whatsapp.exe": "WhatsApp",
  "whatsapp.root.exe": "WhatsApp, new version",
};

export function appName(exe: string, names: Record<string, string>): string {
  const plain = exe.replace(/\.exe$/, "");
  return names[exe] ?? KNOWN[exe] ?? plain.charAt(0).toUpperCase() + plain.slice(1);
}
