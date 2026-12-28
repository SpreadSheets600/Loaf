import { expect, test } from "bun:test";
import type { Day, Session } from "./api";
import { clock, duration, lastDays, sessionLeft, streak, total } from "./words";

const day = (rounds: number, apps: Record<string, number> = {}): Day => ({ focusMs: 0, rounds, strays: 0, subjects: {}, apps });

test("a streak survives a day that has only begun, and ends at a gap", () => {
  const days = { "2026-03-01": day(1), "2026-02-28": day(2), "2026-02-26": day(1) };
  expect(streak(days, "2026-03-01")).toBe(2);
  expect(streak(days, "2026-03-02")).toBe(2);
  expect(streak(days, "2026-03-03")).toBe(0);
});

test("a week ends today and crosses months", () => {
  expect(lastDays("2026-03-02", 3)).toEqual(["2026-02-28", "2026-03-01", "2026-03-02"]);
});

test("what is left of a session counts its breaks, but none after the last round", () => {
  const session: Session = { subject: "", focusMs: 50, breakMs: 10, rounds: 3, round: 1, phase: "focus", leftMs: 20, strays: 0 };
  expect(sessionLeft(session)).toBe(20 + 10 + 50 + 10 + 50);
  expect(sessionLeft({ ...session, phase: "break", leftMs: 4 })).toBe(4 + 50 + 10 + 50);
  expect(sessionLeft({ ...session, round: 3 })).toBe(20);
});

test("times read well", () => {
  expect(clock(3_000_000)).toBe("50:00");
  expect(clock(59_001)).toBe("01:00");
  expect(clock(7_200_000)).toBe("120:00");
  expect(duration(3_600_000)).toBe("1 h");
  expect(duration(4_800_000)).toBe("1 h 20 min");
});

test("days add up, and moments are left out", () => {
  const days = [day(0, { a: 60_000, b: 90_000 }), day(0, { a: 60_000, c: 500 })];
  expect(total(days, "apps")).toEqual([["a", 120_000], ["b", 90_000]]);
});
