import { TelemetryData } from "../types";
import "./TelemetryPane.css";

interface TelemetryPaneProps {
  data: TelemetryData | null;
}

function formatBytes(bytes: number): string {
  const gb = bytes / (1024 * 1024 * 1024);
  if (gb >= 1) {
    return `${gb.toFixed(1)} GB`;
  }
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(0)} MB`;
}

function TelemetryPane({ data }: TelemetryPaneProps) {
  return (
    <div className="telemetry-pane">
      <div className="telemetry-header">System Telemetry</div>
      <div className="telemetry-content">
        <div className="telemetry-card">
          <h3>CPU Usage</h3>
          <div className="telemetry-value cpu">
            {data ? `${data.cpu_usage.toFixed(1)}%` : "--"}
          </div>
          <div className="telemetry-bar">
            <div
              className="telemetry-bar-fill cpu"
              style={{
                width: data ? `${Math.min(data.cpu_usage, 100)}%` : "0%",
              }}
            />
          </div>
        </div>

        <div className="telemetry-card">
          <h3>Memory Usage</h3>
          <div className="telemetry-value memory">
            {data ? `${data.memory_percent.toFixed(1)}%` : "--"}
          </div>
          <div className="telemetry-bar">
            <div
              className="telemetry-bar-fill memory"
              style={{
                width: data ? `${Math.min(data.memory_percent, 100)}%` : "0%",
              }}
            />
          </div>
          <div className="telemetry-detail">
            {data
              ? `${formatBytes(data.memory_used)} / ${formatBytes(data.memory_total)}`
              : "-- / --"}
          </div>
        </div>
      </div>
      <div className="telemetry-timestamp">
        {data ? `Last update: ${data.timestamp}` : "Waiting for data..."}
      </div>
    </div>
  );
}

export default TelemetryPane;
