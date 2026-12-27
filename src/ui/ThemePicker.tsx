import { useState } from "react";
import { applyTheme, savedTheme, THEMES } from "./themes";

/** An icon with a native menu laid invisibly on top of it. */
export function ThemePicker() {
  const [id, setId] = useState(() => savedTheme().id);
  return (
    <span className="icon theme" title="Theme">
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden>
        <circle cx="8" cy="8" r="5.5" fill="none" stroke="currentColor" strokeWidth="1.5" />
        <path d="M8 2.5a5.5 5.5 0 0 1 0 11z" fill="currentColor" />
      </svg>
      <select
        aria-label="Theme"
        value={id}
        onChange={(e) => {
          const theme = THEMES.find((t) => t.id === e.target.value);
          if (!theme) return;
          applyTheme(theme);
          setId(theme.id);
        }}
      >
        {THEMES.map((t) => (
          <option key={t.id} value={t.id}>
            {t.label}
          </option>
        ))}
      </select>
    </span>
  );
}
