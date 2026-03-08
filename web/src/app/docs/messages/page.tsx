import { Metadata } from "next";

export const metadata: Metadata = {
  title: "Message Formats",
  description: "Universal structure of UAIP payloads."
};

export default function MessagesPage() {
  return (
    <>
      <div className="mb-8">
        <p className="text-cyan-500 font-semibold mb-2">Core Protocol</p>
        <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-foreground mb-4">
          Message Formats
        </h1>
        <p className="text-xl text-muted-foreground">
          How data flows symmetrically between devices, the Hub, and AI agents.
        </p>
      </div>

      <h2>The Universal Structure</h2>
      <p>
        Every interaction within UAIP (Commands, Telemetry, and Control) resolves to a unified JSON format at the application level. Protocol Adapters (like OPC UA or Modbus) translate this format back to specific binary representations for hardware.
      </p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
        <pre><code className="language-json">{`{
  "uaip_message": {
    "header": {
      "version": "1.0",
      "message_id": "msg_a1b2c3d4e5f6",
      "priority": "low|normal|high|critical",
      "sender": { "id": "device_smartcam_001" }
    },
    "payload": {
      "action": "read|write|stream|execute|subscribe|notify",
      "device_type": "sensor|actuator|camera",
      "data": { ... }
    }
  }
}`}</code></pre>
      </div>

      <h2>Message Types</h2>

      <h3>1. Commands (AI → Device)</h3>
      <p>Agents send <code>execute</code> payloads to interact with actuators.</p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
        <pre><code className="language-json">{`{
  "payload": {
    "action": "execute",
    "command": "pan_tilt",
    "parameters": {
      "pan": 45,
      "tilt": 30,
      "speed": "medium"
    }
  }
}`}</code></pre>
      </div>

      <h3>2. Telemetry (Device → Hub → AI)</h3>
      <p>Sensors push periodic updates tagged as <code>notify</code> actions.</p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
        <pre><code className="language-json">{`{
  "payload": {
    "action": "notify",
    "telemetry_type": "periodic",
    "measurements": [
      {
        "sensor": "temperature",
        "value": 22.5,
        "unit": "celsius"
      }
    ]
  }
}`}</code></pre>
      </div>

      <h3>3. Events / Alerts</h3>
      <p>Critical edge events that can trigger automated workflows based on High Priority flags.</p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
        <pre><code className="language-json">{`{
  "header": { "priority": "high" },
  "payload": {
    "action": "notify",
    "event_type": "motion_detected",
    "severity": "critical",
    "actions_required": ["alert_user"]
  }
}`}</code></pre>
      </div>

    </>
  );
}
