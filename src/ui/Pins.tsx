import { useState } from "react";
import type { Message, Verdict } from "../chat/types";
import { RegularName } from "./RegularName";

interface Props {
  pins: Message[];
  onRate: (id: number, verdict: Verdict) => void;
}

/** Newest catch on top. Older ones wait behind a count so the chat keeps its space. */
export function Pins({ pins, onRate }: Props) {
  const [expanded, setExpanded] = useState(false);
  if (pins.length === 0) return null;
  const newestFirst = [...pins].reverse();
  const shown = expanded ? newestFirst : newestFirst.slice(0, 1);

  return (
    <section className="pins" aria-label="Pinned catches">
      {shown.map((pin, i) => (
        <article key={pin.id} className="pin">
          <p>{pin.text}</p>
          <footer>
            <span className="author">
              {pin.from !== "you" && pin.from !== "system" && <RegularName id={pin.from} />}
            </span>
            {i === 0 && pins.length > 1 && (
              <button onClick={() => setExpanded(!expanded)} aria-expanded={expanded}>
                {expanded ? "Show less" : `${pins.length - 1} more`}
              </button>
            )}
            <span className="spacer" />
            <button onClick={() => onRate(pin.id, "useful")}>Useful</button>
            <button onClick={() => onRate(pin.id, "wrong")}>Wrong</button>
          </footer>
        </article>
      ))}
    </section>
  );
}
