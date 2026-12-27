import { typingDelay } from "./timing";
import type { Burst, Line } from "./types";

interface Step {
  waitMs: number;
  /** Only silence between bursts speeds up. Typing rhythm always stays natural. */
  isQuiet: boolean;
  line: Line | null;
}

interface Handlers {
  onLine: (line: Line) => void;
  onEnd: () => void;
}

/** Releases lines over time, with pause and adjustable quiet stretches. */
export class ChatPlayer {
  private queue: Step[];
  private timer: ReturnType<typeof setTimeout> | null = null;
  private armedAt = 0;
  private running = false;
  private pace = 1;

  constructor(
    bursts: Burst[],
    private handlers: Handlers,
    private random = Math.random,
  ) {
    this.queue = bursts.flatMap((burst) => [
      { waitMs: burst.quietSeconds * 1000, isQuiet: true, line: null },
      ...this.toSteps(burst.lines),
    ]);
  }

  play() {
    if (this.running) return;
    this.running = true;
    this.arm();
  }

  pause() {
    this.disarm();
    this.running = false;
  }

  setPace(pace: number) {
    this.disarm();
    this.pace = pace;
    if (this.running) this.arm();
  }

  /** Say something next, then pick up where the script left off. */
  interject(lines: Line[]) {
    this.disarm();
    this.queue.unshift(...this.toSteps(lines));
    if (this.running) this.arm();
  }

  private toSteps(lines: Line[]): Step[] {
    return lines.map((line, i) => ({
      waitMs: typingDelay(line, lines[i - 1], this.random),
      isQuiet: false,
      line,
    }));
  }

  private rate(step: Step) {
    return step.isQuiet ? this.pace : 1;
  }

  private arm() {
    const step = this.queue[0];
    if (!step) return;
    this.armedAt = Date.now();
    this.timer = setTimeout(() => this.fire(), step.waitMs / this.rate(step));
  }

  /** Stop the clock, keeping whatever wait is left on the current step. */
  private disarm() {
    if (this.timer === null) return;
    clearTimeout(this.timer);
    this.timer = null;
    const step = this.queue[0];
    if (step) step.waitMs = Math.max(0, step.waitMs - (Date.now() - this.armedAt) * this.rate(step));
  }

  private fire() {
    this.timer = null;
    const step = this.queue.shift();
    if (step?.line) this.handlers.onLine(step.line);
    if (this.queue.length === 0) this.handlers.onEnd();
    // A handler may have paused or interjected, which arms its own timer.
    if (this.running && this.timer === null) this.arm();
  }
}
