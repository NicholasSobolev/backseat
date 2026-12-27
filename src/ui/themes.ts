import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export interface Theme {
  id: string;
  label: string;
  scheme: "dark" | "light";
  colors: Record<
    "bg" | "raised" | "line" | "hover" | "text" | "muted" | "expert" | "newbie" | "mod" | "focus",
    `#${string}`
  >;
}

const DARK_NAMES = { expert: "#e2a868", newbie: "#76c7b4", mod: "#aba0ee", focus: "#6f9fe8" } as const;

export const THEMES: [Theme, ...Theme[]] = [
  {
    id: "space",
    label: "Space black",
    scheme: "dark",
    colors: { bg: "#09090a", raised: "#131315", line: "#212124", hover: "#303034", text: "#e4e4e8", muted: "#8b8b94", ...DARK_NAMES },
  },
  {
    id: "graphite",
    label: "Graphite",
    scheme: "dark",
    colors: { bg: "#161618", raised: "#1e1e21", line: "#2a2a2e", hover: "#3a3a40", text: "#dedee3", muted: "#8f8f99", ...DARK_NAMES },
  },
  {
    id: "latte",
    label: "Latte",
    scheme: "light",
    colors: {
      bg: "#e5dacb",
      raised: "#dccfbd",
      line: "#cdbda7",
      hover: "#bfad94",
      text: "#30271e",
      muted: "#5f5244",
      expert: "#7d420d",
      newbie: "#1d5a4f",
      mod: "#543f96",
      focus: "#2f5fa8",
    },
  },
];

const STORAGE_KEY = "theme";

export function savedTheme(): Theme {
  const id = localStorage.getItem(STORAGE_KEY);
  return THEMES.find((t) => t.id === id) ?? THEMES[0];
}

export function applyTheme(theme: Theme) {
  localStorage.setItem(STORAGE_KEY, theme.id);
  const root = document.documentElement.style;
  root.colorScheme = theme.scheme;
  for (const [name, value] of Object.entries(theme.colors)) root.setProperty(`--${name}`, value);

  // Keep the native frame in step, so resizing and menus don't flash another theme.
  if (isTauri()) {
    const native = getCurrentWindow();
    Promise.all([native.setTheme(theme.scheme), native.setBackgroundColor(theme.colors.bg)]).catch((error) =>
      console.error("Could not theme the native window", error),
    );
  }
}
