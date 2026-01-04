import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Message, TelemetryData } from "./types";
import Header from "./components/Header";
import MessagesPane from "./components/MessagesPane";
import TelemetryPane from "./components/TelemetryPane";
import MessageInput from "./components/MessageInput";
import "./App.css";

function App() {
  const [messages, setMessages] = useState<Message[]>([]);
  const [telemetry, setTelemetry] = useState<TelemetryData | null>(null);

  // Load initial messages and telemetry
  useEffect(() => {
    const loadInitialData = async () => {
      try {
        const msgs = await invoke<Message[]>("get_messages");
        setMessages(msgs);
      } catch (error) {
        console.error("Failed to load messages:", error);
      }

      try {
        const data = await invoke<TelemetryData>("get_telemetry");
        setTelemetry(data);
      } catch (error) {
        console.error("Failed to get telemetry:", error);
      }
    };

    loadInitialData();
  }, []);

  // Listen for new messages
  useEffect(() => {
    const unlisten = listen<Message>("new-message", (event) => {
      console.log("New message received:", event.payload);
      setMessages((prev) => [...prev, event.payload]);
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // Listen for telemetry updates
  useEffect(() => {
    const unlisten = listen<TelemetryData>("telemetry-update", (event) => {
      console.log("Telemetry update:", event.payload);
      setTelemetry(event.payload);
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // Listen for messages cleared
  useEffect(() => {
    const unlisten = listen("messages-cleared", () => {
      setMessages([]);
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const sendMessage = useCallback(async (content: string) => {
    try {
      await invoke("send_message", { content, sender: "User" });
      console.log("Message sent");
    } catch (error) {
      console.error("Failed to send message:", error);
    }
  }, []);

  return (
    <div className="app">
      <Header />
      <div className="main-container">
        <MessagesPane messages={messages} />
        <TelemetryPane data={telemetry} />
      </div>
      <MessageInput onSend={sendMessage} />
    </div>
  );
}

export default App;
