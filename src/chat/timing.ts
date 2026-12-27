import type { Line } from "./types";

const MIN_MS = 1200;
const MAX_MS = 7000;

/** How long someone would plausibly take to read the last message and type this one. */
export function typingDelay(line: Line, previous: Line | undefined, random = Math.random): number {
  const reading = previous && previous.from !== line.from ? 900 : 300;
  const typing = line.text.length * 48;
  const hesitation = random() * 1400;
  return Math.min(MAX_MS, Math.max(MIN_MS, reading + typing + hesitation));
}
