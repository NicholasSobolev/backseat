import { SCENES } from "../demo/scenes";

interface Props {
  sceneId: string;
  fast: boolean;
  onScene: (id: string) => void;
  onFast: (fast: boolean) => void;
  onRestart: () => void;
  onExit: () => void;
}

/** Controls for judging the feel. Goes away once chat is real. */
export function DemoBar({ sceneId, fast, onScene, onFast, onRestart, onExit }: Props) {
  return (
    <div className="demo">
      <span className="status">Demo</span>
      <span className="spacer" />
      <span className="picker">
        <select value={sceneId} onChange={(e) => onScene(e.target.value)} aria-label="Demo scene">
          {SCENES.map((s) => (
            <option key={s.id} value={s.id}>
              {s.label}
            </option>
          ))}
        </select>
      </span>
      <button onClick={() => onFast(!fast)} aria-pressed={fast} title="Shorten the quiet stretches">
        Skip quiet
      </button>
      <button onClick={onRestart}>Restart</button>
      <button onClick={onExit}>Exit</button>
    </div>
  );
}
