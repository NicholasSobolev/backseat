import type { Burst, Line } from "../chat/types";

export interface Scene {
  id: string;
  label: string;
  goal: string;
  bursts: Burst[];
}

const expert = (text: string): Line => ({ from: "expert", text });
const newbie = (text: string): Line => ({ from: "newbie", text });
const mod = (text: string): Line => ({ from: "mod", text });
const pinned = (line: Line): Line => ({ ...line, pin: true });

export const SCENES: Scene[] = [
  {
    id: "beat",
    label: "Beat",
    goal: "Finish the drop",
    bursts: [
      {
        quietSeconds: 4,
        lines: [mod("the drop, nothing else. got it"), newbie("what goes in a drop"), expert("less than people think")],
      },
      {
        quietSeconds: 80,
        lines: [
          newbie("why are there two tracks called kick"),
          expert("layering. one for the click, one for the low end"),
          newbie("both eqs are flat though"),
          expert("then they're both doing the low end. good question actually"),
        ],
      },
      {
        quietSeconds: 150,
        lines: [pinned(expert("bass is on insert 4 and it's hitting red. pull that fader before you touch the master"))],
      },
      {
        quietSeconds: 210,
        lines: [
          mod("intro's had a lot of love. bar 33 is still empty"),
          newbie("is bar 33 the drop"),
          mod("bar 33 is the drop"),
        ],
      },
      { quietSeconds: 240, lines: [expert("there it is. leave the gap before the snare")] },
      {
        quietSeconds: 180,
        lines: [pinned(expert("the bass pattern stops at bar 40, drums run to 48. on purpose?"))],
      },
      { quietSeconds: 200, lines: [mod("good place to stand up for five minutes")] },
    ],
  },
  {
    id: "essay",
    label: "Essay",
    goal: "Draft the intro and first section",
    bursts: [
      { quietSeconds: 4, lines: [mod("intro and section one. the rest can wait")] },
      {
        quietSeconds: 100,
        lines: [
          newbie("what's the essay arguing"),
          expert("paragraph three, second sentence. it should be paragraph one"),
          newbie("oh that's a good sentence"),
        ],
      },
      {
        quietSeconds: 170,
        lines: [pinned(expert("you say 1987 in the intro and 1978 under the second heading. one of them is wrong"))],
      },
      { quietSeconds: 220, lines: [mod("that's the title rewritten four times. section one has two lines")] },
      {
        quietSeconds: 200,
        lines: [newbie("who is \"they\" in the last paragraph"), expert("three candidates. name them")],
      },
      { quietSeconds: 210, lines: [expert("cutting that paragraph was right")] },
    ],
  },
  {
    id: "code",
    label: "Code",
    goal: "Fix the login redirect",
    bursts: [
      { quietSeconds: 4, lines: [mod("one bug. login redirect")] },
      {
        quietSeconds: 90,
        lines: [
          newbie("where does it send you now"),
          newbie("like when it breaks"),
          expert("worth writing down before changing anything"),
        ],
      },
      {
        quietSeconds: 160,
        lines: [pinned(expert("line 42 returns before the session is saved. the redirect runs without it"))],
      },
      {
        quietSeconds: 200,
        lines: [
          newbie("is the css file part of the login bug"),
          mod("it is not"),
        ],
      },
      { quietSeconds: 180, lines: [pinned(expert("test says 1 skipped. that's the redirect one"))] },
      { quietSeconds: 200, lines: [mod("green. commit before you tidy")] },
    ],
  },
];

/** The demo can't answer real questions, so the regulars say so. */
export const DEMO_REPLIES: Line[][] = [
  [mod("we're on a script right now, nobody can see your screen. ask again once we can look")],
  [newbie("i'd love to know too"), expert("can't see it yet. not guessing")],
  [expert("no screen, no opinion. this is still the demo")],
];
