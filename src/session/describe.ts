import type { Look, Status } from "./native";

export function describeStatus(status: Status): string {
  switch (status.state) {
    case "watching":
      return `Can see ${status.app}`;
    case "blocked":
      return `Can't see ${status.app}: ${status.reason}`;
    case "paused":
      return "Paused, can't see anything";
    default:
      return "Can't see anything right now";
  }
}

export function describeLook(look: Look): string {
  switch (look.outcome) {
    case "new":
      return `Looked at ${look.app}`;
    case "unchanged":
      return `Checked ${look.app}, nothing much changed`;
    case "discarded":
      return `Threw away a look at ${look.app}, it changed midway`;
    case "failed":
      return `Couldn't look at ${look.app}. ${look.message}`;
  }
}
