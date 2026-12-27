import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SCENES } from "../demo/scenes";
import { ChatPlayer } from "./player";
import { typingDelay } from "./timing";
import type { Burst, Line } from "./types";

const line = (text: string, from: Line["from"] = "expert"): Line => ({ from, text });
const SHORT_MS = 1200; // the minimum typing delay, which "a" and "b" both hit

function setup(bursts: Burst[]) {
  const said: string[] = [];
  const onEnd = vi.fn();
  const player = new ChatPlayer(bursts, { onLine: (l) => said.push(l.text), onEnd }, () => 0);
  return { player, said, onEnd };
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

describe("ChatPlayer", () => {
  it("stays silent through the quiet stretch, then speaks in order and ends once", () => {
    const { player, said, onEnd } = setup([{ quietSeconds: 60, lines: [line("a"), line("b")] }]);
    player.play();
    vi.advanceTimersByTime(60_000 + SHORT_MS - 1);
    expect(said).toEqual([]);
    vi.advanceTimersByTime(1);
    expect(said).toEqual(["a"]);
    vi.advanceTimersByTime(SHORT_MS);
    expect(said).toEqual(["a", "b"]);
    expect(onEnd).toHaveBeenCalledTimes(1);
  });

  it("says nothing while paused and keeps the remaining wait", () => {
    const { player, said } = setup([{ quietSeconds: 10, lines: [line("a")] }]);
    player.play();
    vi.advanceTimersByTime(9_000);
    player.pause();
    vi.advanceTimersByTime(600_000);
    expect(said).toEqual([]);
    player.play();
    vi.advanceTimersByTime(1_000 + SHORT_MS - 1);
    expect(said).toEqual([]);
    vi.advanceTimersByTime(1);
    expect(said).toEqual(["a"]);
  });

  it("shortens silence but not typing when the pace changes midway", () => {
    const { player, said } = setup([{ quietSeconds: 100, lines: [line("a")] }]);
    player.play();
    vi.advanceTimersByTime(50_000);
    player.setPace(10);
    vi.advanceTimersByTime(5_000 + SHORT_MS - 1);
    expect(said).toEqual([]);
    vi.advanceTimersByTime(1);
    expect(said).toEqual(["a"]);
  });

  it("answers an interjection first, then resumes the script", () => {
    const { player, said } = setup([{ quietSeconds: 10, lines: [line("a")] }]);
    player.play();
    vi.advanceTimersByTime(4_000);
    player.interject([line("b")]);
    vi.advanceTimersByTime(SHORT_MS);
    expect(said).toEqual(["b"]);
    vi.advanceTimersByTime(6_000 + SHORT_MS);
    expect(said).toEqual(["b", "a"]);
  });

  it("holds an interjection made while paused", () => {
    const { player, said } = setup([]);
    player.interject([line("b")]);
    vi.advanceTimersByTime(60_000);
    expect(said).toEqual([]);
    player.play();
    vi.advanceTimersByTime(SHORT_MS);
    expect(said).toEqual(["b"]);
  });
});

describe("typingDelay", () => {
  it("takes longer for longer messages, within bounds", () => {
    const short = typingDelay(line("ok"), undefined, () => 0);
    const medium = typingDelay(line("x".repeat(60)), undefined, () => 0);
    const long = typingDelay(line("x".repeat(500)), undefined, () => 1);
    expect(short).toBe(1200);
    expect(medium).toBeGreaterThan(short);
    expect(long).toBe(7000);
  });
});

describe("demo scenes", () => {
  it("never claims to hear anything", () => {
    const lines = SCENES.flatMap((s) => s.bursts.flatMap((b) => b.lines));
    for (const l of lines) expect(l.text).not.toMatch(/\b(hear|heard|sounds?|sounding|loud|listen\w*)\b/i);
  });
});
