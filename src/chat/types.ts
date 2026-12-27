export type RegularId = "expert" | "newbie" | "mod";

/** One thing a regular says. `pin` marks a catch worth keeping on screen. */
export interface Line {
  from: RegularId;
  text: string;
  pin?: boolean;
}

/** A stretch of silence, then a short exchange. */
export interface Burst {
  quietSeconds: number;
  lines: Line[];
}

export interface Message {
  id: number;
  at: Date;
  from: RegularId | "you" | "system";
  text: string;
  pin: boolean;
}

export type Verdict = "useful" | "wrong";
