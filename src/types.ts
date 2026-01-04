export interface Message {
  id: number;
  sender: string;
  content: string;
  timestamp: string;
  message_type: "user" | "system" | "telemetry";
}

export interface TelemetryData {
  cpu_usage: number;
  memory_used: number;
  memory_total: number;
  memory_percent: number;
  timestamp: string;
}
