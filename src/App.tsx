import { useEffect, useState } from "react";
import { DemoScreen } from "./demo/DemoScreen";
import { native } from "./session/native";
import { SessionScreen } from "./session/SessionScreen";
import { StartScreen } from "./session/StartScreen";

type Screen = { name: "start" } | { name: "demo" } | { name: "session"; goal: string };

export function App() {
  const [screen, setScreen] = useState<Screen>({ name: "start" });
  const toStart = () => setScreen({ name: "start" });

  // A reloaded page has forgotten its session, so nothing should still be watching.
  useEffect(() => void native.end(), []);

  switch (screen.name) {
    case "start":
      return <StartScreen onStart={(goal) => setScreen({ name: "session", goal })} onDemo={() => setScreen({ name: "demo" })} />;
    case "demo":
      return <DemoScreen onExit={toStart} />;
    case "session":
      return <SessionScreen goal={screen.goal} onEnd={toStart} />;
  }
}
