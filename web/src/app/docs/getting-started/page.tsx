import { Metadata } from "next";

export const metadata: Metadata = {
  title: "Getting Started",
  description: "Install and run your first UAIP Hub."
};

export default function GettingStartedPage() {
  return (
    <>
      <div className="mb-8">
        <p className="text-cyan-500 font-semibold mb-2">Get started</p>
        <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-foreground mb-4">
          Quickstart Guide
        </h1>
        <p className="text-xl text-muted-foreground">
          Deploy the UAIP Hub locally and connect your first AI agent in under 5 minutes.
        </p>
      </div>

      <h2>Requirements</h2>
      <ul>
        <li><strong>Docker & Docker Compose</strong> (for easy platform deployment)</li>
        <li><strong>Node.js 18+</strong> (if running the Web UI locally)</li>
        <li><strong>Rust toolchain</strong> (only if compiling the Hub from source)</li>
      </ul>

      <h2>1. Start the Platform</h2>
      <p>
        The easiest way to start the UAIP Hub, along with its internal routing dependencies (like Redis/NATS for pubsub if enabled) and the UI, is via the provided Docker Compose stack.
      </p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm">
        <pre className="text-cyan-600 dark:text-cyan-400"><code>git clone https://github.com/UAIP-Universal-AI-Integration-Protocol/UAIP.git
          cd UAIP
          docker-compose -f docker-compose.dev.yml up -d</code></pre>
      </div>

      <p>This will spin up:</p>
      <ul>
        <li><strong>uaip-core:</strong> The main Hub (Port 8080 API / 8883 MQTT / 8081 WebRTC)</li>
        <li><strong>uaip-web:</strong> The Dashboard you are reading right now (Port 3000)</li>
        <li><strong>prom & grafana:</strong> Observability stack</li>
      </ul>

      <h2>2. Generating an AI Agent Token</h2>
      <p>
        Before your AI (like a local Python script or an instance of Claude) can talk to the Hub, it needs a JWT token.
      </p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
        <pre><code className="language-bash">{`curl -X POST http://localhost:8080/api/v1/auth/token \\
  -H "Content-Type: application/json" \\
  -d &#39;{
    "grant_type": "client_credentials",
    "client_id": "ai_agent_claude_001",
    "client_secret": "LOCAL_DEV_SECRET",
    "scope": "read:devices write:commands"
  }&#39;`}</code></pre>
      </div>

      <h2>3. Interacting with Devices</h2>
      <p>
        Once authenticated, the AI can query the Registry layer to find all discovered devices (e.g., via mDNS) on your network.
      </p>

      <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
        <pre><code className="language-bash">{`curl -X GET http://localhost:8080/api/v1/registry/devices \\
          -H "Authorization: Bearer YOUR_JWT_TOKEN"`}</code></pre>
      </div>

      <p>
        In the next section, you&#39;ll learn about the deep mechanics behind the Hub Architecture.
      </p>
    </>
  );
}
