import { useCallback, useEffect, useRef, useState } from "react";
import { ChatPlayer } from "../chat/player";
import type { Message, Verdict } from "../chat/types";
import { DEMO_REPLIES, SCENES } from "./scenes";
import { native, unlisten } from "../session/native";
import { Composer } from "../ui/Composer";
import { DemoBar } from "../ui/DemoBar";
import { Feed } from "../ui/Feed";
import { Header } from "../ui/Header";
import { Pins } from "../ui/Pins";

const FAST_PACE = 15;
const MAX_MESSAGES = 500;

/** The scripted chat from step 1. It never captures anything. */
export function DemoScreen({ onExit }: { onExit: () => void }) {
  const [sceneId, setSceneId] = useState(SCENES[0]!.id);
  const [run, setRun] = useState(0);
  const [startedAt, setStartedAt] = useState(Date.now);
  const [messages, setMessages] = useState<Message[]>([]);
  const [verdicts, setVerdicts] = useState<Record<number, Verdict>>({});
  const [paused, setPaused] = useState(false);
  const [fast, setFast] = useState(false);

  const nextId = useRef(1);
  const asked = useRef(0);
  const player = useRef<ChatPlayer | null>(null);
  const scene = SCENES.find((s) => s.id === sceneId)!;

  const post = useCallback((from: Message["from"], text: string, pin = false) => {
    const message = { id: nextId.current++, at: new Date(), from, text, pin };
    setMessages((all) => [...all, message].slice(-MAX_MESSAGES));
  }, []);

  useEffect(() => {
    setMessages([]);
    setVerdicts({});
    setPaused(false);
    setStartedAt(Date.now());
    let ended = false;
    const current = new ChatPlayer(scene.bursts, {
      onLine: (line) => post(line.from, line.text, line.pin),
      onEnd: () => {
        if (!ended) post("system", "End of the demo script");
        ended = true;
      },
    });
    player.current = current;
    current.play();
    return () => current.pause();
  }, [scene, run, post]);

  useEffect(() => {
    if (paused) player.current?.pause();
    else player.current?.play();
  }, [paused]);

  useEffect(() => unlisten(native.onPauseHotkey(() => setPaused((p) => !p))), []);

  // Also runs on a new scene, whose player starts at normal pace.
  useEffect(() => player.current?.setPace(fast ? FAST_PACE : 1), [fast, scene, run]);

  const ask = (text: string) => {
    post("you", text);
    player.current?.interject(DEMO_REPLIES[asked.current++ % DEMO_REPLIES.length]!);
  };

  return (
    <main className={paused ? "app paused" : "app"}>
      <Header goal={scene.goal} startedAt={startedAt} paused={paused} onTogglePause={() => setPaused(!paused)} />
      <Pins
        key={`${sceneId}-${run}`}
        pins={messages.filter((m) => m.pin && !verdicts[m.id])}
        onRate={(id, verdict) => setVerdicts((all) => ({ ...all, [id]: verdict }))}
      />
      <Feed messages={messages} />
      <Composer paused={paused} onAsk={ask} />
      <DemoBar sceneId={sceneId} fast={fast} onScene={setSceneId} onFast={setFast} onRestart={() => setRun(run + 1)} onExit={onExit} />
    </main>
  );
}
