import { useState, useCallback, KeyboardEvent } from "react";
import "./MessageInput.css";

interface MessageInputProps {
  onSend: (content: string) => void;
}

function MessageInput({ onSend }: MessageInputProps) {
  const [content, setContent] = useState("");

  const handleSend = useCallback(() => {
    const trimmed = content.trim();
    if (trimmed) {
      onSend(trimmed);
      setContent("");
    }
  }, [content, onSend]);

  const handleKeyPress = useCallback(
    (e: KeyboardEvent<HTMLInputElement>) => {
      if (e.key === "Enter") {
        handleSend();
      }
    },
    [handleSend]
  );

  return (
    <div className="input-area">
      <input
        type="text"
        value={content}
        onChange={(e) => setContent(e.target.value)}
        onKeyUp={handleKeyPress}
        placeholder="Type a message..."
        autoComplete="off"
        autoFocus
      />
      <button onClick={handleSend}><span>Send</span></button>
    </div>
  );
}

export default MessageInput;
