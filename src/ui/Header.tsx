import { useEffect, useState } from "react";
import { ThemePicker } from "./ThemePicker";

interface Props {
  goal: string;
  startedAt: number;
  paused: boolean;
  onTogglePause: () => void;
}

function elapsed(since: number) {
  const minutes = Math.max(0, Math.floor((Date.now() - since) / 60_000));
  return minutes < 60 ? `${minutes}m` : `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
}

export function Header({ goal, startedAt, paused, onTogglePause }: Props) {
  const [, tick] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => tick((n) => n + 1), 10_000);
    return () => clearInterval(timer);
  }, []);

  return (
    <header className="header" data-tauri-drag-region>
      <span className="goal" title={goal} data-tauri-drag-region>
        {goal}
      </span>
      <span className="elapsed" data-tauri-drag-region>
        {elapsed(startedAt)}
      </span>
      <ThemePicker />
      <button className="icon" onClick={onTogglePause} aria-label={paused ? "Resume chat" : "Pause chat"} title={`${paused ? "Resume" : "Pause"} (Control-Option-P)`}>
        <svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden>
          {paused ? <path d="M4.5 2.8v10.4L13 8z" /> : <path d="M4 3h2.6v10H4zM9.4 3H12v10H9.4z" />}
        </svg>
      </button>
    </header>
  );
}
