import { useCallback, useEffect, useState } from "react";
import { ThemePicker } from "../ui/ThemePicker";
import { native, type Setup } from "./native";

interface Props {
  onStart: (goal: string) => void;
  onDemo: () => void;
}

export function StartScreen({ onStart, onDemo }: Props) {
  const [goal, setGoal] = useState("");
  const [setup, setSetup] = useState<Setup | null>(null);
  /** Choices made here, on top of what was saved. */
  const [choices, setChoices] = useState<Record<string, boolean>>({});
  const [askedPermission, setAskedPermission] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(() => {
    native.setup().then(setSetup, (e) => setError(String(e)));
  }, []);

  // Apps open and close while this screen is up, so look again on every return to it.
  useEffect(() => {
    refresh();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [refresh]);

  const isAllowed = (app: Setup["apps"][number]) => !app.blocked && (choices[app.id] ?? app.allowed);
  const allowed = setup?.apps.filter(isAllowed) ?? [];
  const ready = goal.trim() !== "" && allowed.length > 0 && setup?.canCapture === true;

  const start = async () => {
    try {
      await native.start(allowed.map(({ id, name }) => ({ id, name })));
      onStart(goal.trim());
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <main className="app">
      <header className="header" data-tauri-drag-region>
        <span className="goal" data-tauri-drag-region>
          Backseat
        </span>
        <ThemePicker />
      </header>
      <form
        className="start"
        onSubmit={(e) => {
          e.preventDefault();
          if (ready) void start();
        }}
      >
        <label className="field">
          What are you working on?
          <input
            autoFocus
            value={goal}
            onChange={(e) => setGoal(e.target.value)}
            placeholder="Finish the drop"
            maxLength={120}
            autoComplete="off"
          />
        </label>

        <fieldset>
          <legend>Chat may see</legend>
          <div className="apps">
            {setup?.apps.map((app) => (
              <label key={app.id} className="choice" aria-disabled={app.blocked !== null}>
                <input
                  type="checkbox"
                  checked={isAllowed(app)}
                  disabled={app.blocked !== null}
                  onChange={(e) => setChoices({ ...choices, [app.id]: e.target.checked })}
                />
                <span className="app-name">{app.name}</span>
                {app.blocked && <span className="why">{app.blocked}</span>}
              </label>
            ))}
            {setup?.apps.length === 0 && <p className="why">Open the app you'll be working in, then come back.</p>}
          </div>
        </fieldset>

        {setup && !setup.canCapture && (
          <div className="notice">
            <p>
              {askedPermission
                ? "Turn Backseat on under Screen Recording, then relaunch."
                : "macOS needs your OK before Backseat can see a window."}
            </p>
            {askedPermission ? (
              <button type="button" className="solid" onClick={() => void native.relaunch()}>
                Relaunch
              </button>
            ) : (
              <button
                type="button"
                className="solid"
                onClick={() => {
                  setAskedPermission(true);
                  void native.requestCapturePermission();
                }}
              >
                Allow
              </button>
            )}
          </div>
        )}
        {setup && !setup.hotkeyWorks && (
          <p className="why wrap">Another app uses Control-Option-P, so pause with the button instead.</p>
        )}
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}

        <button className="primary" disabled={!ready}>
          Start
        </button>
        <footer>
          <span>Nothing leaves this Mac</span>
          <button type="button" onClick={onDemo}>
            Demo chat
          </button>
        </footer>
      </form>
    </main>
  );
}
