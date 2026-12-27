import { useState } from "react";

export function Composer({ paused, onAsk }: { paused: boolean; onAsk: (text: string) => void }) {
  const [text, setText] = useState("");
  return (
    <form
      className="composer"
      onSubmit={(e) => {
        e.preventDefault();
        const question = text.trim();
        if (!question || paused) return;
        onAsk(question);
        setText("");
      }}
    >
      <input
        value={text}
        onChange={(e) => setText(e.target.value)}
        disabled={paused}
        placeholder={paused ? "Chat is paused" : "Ask chat"}
        aria-label="Ask chat"
        maxLength={500}
        autoComplete="off"
      />
    </form>
  );
}
