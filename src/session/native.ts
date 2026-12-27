import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface AppChoice {
  id: string;
  name: string;
  allowed: boolean;
  /** Set when this app can never be allowed. */
  blocked: string | null;
}

export interface Setup {
  apps: AppChoice[];
  canCapture: boolean;
  hotkeyWorks: boolean;
}

export type Status =
  | { state: "idle" | "paused" | "waiting" }
  | { state: "watching"; app: string }
  | { state: "blocked"; app: string; reason: string };

export type Look =
  | { outcome: "new"; app: string; image: string }
  | { outcome: "unchanged" | "discarded"; app: string }
  | { outcome: "failed"; app: string; message: string };

export const native = {
  setup: () => invoke<Setup>("setup"),
  requestCapturePermission: () => invoke<void>("request_capture_permission"),
  relaunch: () => invoke<void>("relaunch"),
  start: (allowed: { id: string; name: string }[]) => invoke<void>("start_session", { allowed }),
  setPaused: (paused: boolean) => invoke<void>("set_paused", { paused }),
  end: () => invoke<void>("end_session"),
  status: () => invoke<Status>("status"),
  onStatus: (use: (status: Status) => void) => listen<Status>("status", (e) => use(e.payload)),
  onLook: (use: (look: Look) => void) => listen<Look>("look", (e) => use(e.payload)),
  onPauseHotkey: (use: () => void) => listen("pause-hotkey", use),
};

/** Turns Tauri's async unsubscribe into the cleanup function React expects. */
export function unlisten(...subscriptions: Promise<UnlistenFn>[]) {
  return () => {
    for (const s of subscriptions) void s.then((stop) => stop());
  };
}
