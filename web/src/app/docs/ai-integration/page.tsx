import { Metadata } from "next";

export const metadata: Metadata = {
    title: "AI Integration & Orchestration",
    description: "Give LLMs Agency over hardware."
};

export default function AIIntegrationPage() {
    return (
        <>
            <div className="mb-8">
                <p className="text-cyan-500 font-semibold mb-2">Platform Features</p>
                <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-foreground mb-4">
                    AI Integration
                </h1>
                <p className="text-xl text-muted-foreground">
                    How LLMs and intelligent agents consume telemetry and actuate hardware.
                </p>
            </div>

            <h2>Giving Agency to Models</h2>
            <p>
                UAIP is fundamentally designed to allow LLMs (Large Language Models like GPT-4, Claude) and local inference engines to safely perceive and influence the physical world.
            </p>

            <p>
                Instead of writing static <em>if-this-then-that</em> rules, AI agents subscribe to topics from the Hub&#39;s message broker. They receive telemetry payloads as JSON context, make intelligent decisions, and send back JSON <code>execute</code> commands.
            </p>

            <h2>Architecture of an AI Agent Session</h2>
            <ol>
                <li>
                    <strong>OAuth2 Logon</strong>: The Agent requests a short-lived scoped JWT.
                </li>
                <li>
                    <strong>Registry Query</strong>: The Agent pulls physical devices layout from <code>/api/registry</code> to build its System Context.
                </li>
                <li>
                    <strong>Subscription</strong>: The Agent connects to the WebSocket stream and subscribes to events matching its purview (e.g., <code>security_camera_events</code>).
                </li>
                <li>
                    <strong>Actuation</strong>: When receiving an event, the Agent decides on the output and triggers hardware actuation (e.g., locking a door).
                </li>
            </ol>

            <h2>Safety and Boundaries</h2>
            <p>
                Allowing an autonomous model to control environments requires hard constraints. UAIP manages this through its strict RBAC layer.
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
                <pre><code className="language-json">{`{
  "permission_model": {
    "ai_agent": {
      "can": [
        "read:devices",
        "write:commands:routine",
        "subscribe:events"
      ],
      "requires_approval": [
        "write:commands:critical_machinery"
      ]
    }
  }
}`}</code></pre>
            </div>

            <p>
                If an AI algorithm hallucinations and tries to actuate a critical system, the payload is intercepted by the Hub&#39;s Rule Engine and redirected to a Human-in-the-Loop priority queue.
            </p>

        </>
    );
}
