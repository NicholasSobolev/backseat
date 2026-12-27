import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { Message } from "../chat/types";
import { RegularName } from "./RegularName";

const clock = new Intl.DateTimeFormat([], { hour: "numeric", minute: "2-digit", hour12: false });

function Row({ message }: { message: Message }) {
  const { from, text, at, pin } = message;
  return (
    <div className={`row ${from === "system" ? "system" : ""} ${pin ? "caught" : ""}`}>
      <time>{clock.format(at)}</time>{" "}
      {from !== "system" && (
        <>
          {from === "you" ? <span className="name">you</span> : <RegularName id={from} />}
          <span className="colon">: </span>
        </>
      )}
      <span>{text}</span>
    </div>
  );
}

/** Follows the newest message unless you scroll up to read. */
export function Feed({ messages }: { messages: Message[] }) {
  const scroller = useRef<HTMLDivElement>(null);
  const following = useRef(true);
  const [seenId, setSeenId] = useState<number | null>(null);

  const toBottom = () => {
    const el = scroller.current;
    if (el) el.scrollTop = el.scrollHeight;
  };

  useLayoutEffect(() => {
    if (following.current) toBottom();
  }, [messages]);

  // Pins opening or the window resizing must not knock the feed off the bottom.
  useEffect(() => {
    const observer = new ResizeObserver(() => following.current && toBottom());
    if (scroller.current) observer.observe(scroller.current);
    return () => observer.disconnect();
  }, []);

  const onScroll = () => {
    const el = scroller.current;
    if (!el) return;
    const atBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
    if (atBottom === following.current) return;
    following.current = atBottom;
    setSeenId(atBottom ? null : (messages.at(-1)?.id ?? 0));
  };

  const unseen = seenId === null ? 0 : messages.filter((m) => m.id > seenId).length;

  return (
    <div className="feed">
      <div className="scroller" ref={scroller} onScroll={onScroll} role="log" aria-label="Chat" tabIndex={0}>
        <div className="rows">
          {messages.map((m) => (
            <Row key={m.id} message={m} />
          ))}
        </div>
      </div>
      {unseen > 0 && (
        <button className="jump" onClick={toBottom}>
          {unseen} new
        </button>
      )}
    </div>
  );
}
