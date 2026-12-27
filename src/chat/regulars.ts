import type { RegularId } from "./types";

export const REGULARS: Record<RegularId, { name: string; role: string }> = {
  expert: { name: "sidechain_steve", role: "the expert" },
  newbie: { name: "wait_why", role: "the newbie" },
  mod: { name: "modlin", role: "the mod" },
};
