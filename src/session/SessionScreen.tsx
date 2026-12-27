import { useEffect, useRef, useState } from "react";
import type { Message } from "../chat/types";
import { Feed } from "../ui/Feed";
import { Header } from "../ui/Header";
import { describeLook, describeStatus } from "./describe";
import { native, unlisten, type Status } from "./native";

interface Picture {
  app: string;
  image: string;
  at: Date;
}

const MAX_MESSAGES = 500;

/** Step 2: shows exactly what chat would see. The regulars move in here in step 3. */
export function SessionScreen({ goal, onEnd }: { goal: string; onEnd: () => void }) {
  const [startedAt] = useState(Date.now);
  const [status, setStatus] = useState<Status>({ state: "waiting" });
  const [picture, setPicture] = useState<Picture | null>(null);
  const [log, setLog] = useState<Message[]>([]);
  const nextId = useRef(1);

  useEffect(() => {
    const note = (text: string) => {
      const message: Message = { id: nextId.current++, at: new Date(), from: "system", text, pin: false };
      setLog((all) => [...all, message].slice(-MAX_MESSAGES));
    };
    const onStatus = (next: Status) => {
      setStatus(next);
      if (next.state === "blocked") note(describeStatus(next));
      if (next.state === "paused") setPicture(null);
    };
    void native.status().then(setStatus);
    return unlisten(
      native.onStatus(onStatus),
      native.onLook((look) => {
        note(describeLook(look));
        if (look.outcome === "new") setPicture({ app: look.app, image: look.image, at: new Date() });
      }),
    );
  }, []);

  const paused = status.state === "paused";

  return (
    <main className="app">
      <Header goal={goal} startedAt={startedAt} paused={paused} onTogglePause={() => void native.setPaused(!paused)} />
      <p className="seeing" data-on={status.state === "watching"} role="status">
        <span>{describeStatus(status)}</span>
      </p>
      <figure className="preview">
        {picture ? (
          <img src={picture.image} alt={`The last look at ${picture.app}`} />
        ) : (
          <figcaption>{paused ? "The last picture was deleted" : "What chat sees will show up here"}</figcaption>
        )}
      </figure>
      <Feed messages={log} />
      <div className="demo">
        <span className="status">Preview only, nothing is sent</span>
        <span className="spacer" />
        <button
          onClick={() => {
            void native.end();
            onEnd();
          }}
        >
          End
        </button>
      </div>
    </main>
  );
}
