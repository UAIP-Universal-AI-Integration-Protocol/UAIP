import { Metadata } from "next";

export const metadata: Metadata = {
    title: "Security & Authentication",
    description: "X.509, mTLS, JWT, and RBAC in UAIP."
};

export default function SecurityPage() {
    return (
        <>
            <div className="mb-8">
                <p className="text-cyan-500 font-semibold mb-2">Core Protocol</p>
                <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-foreground mb-4">
                    Security & Authentication
                </h1>
                <p className="text-xl text-muted-foreground">
                    Zero-trust architecture enforcing Identity for both AI models and IoT Hardware.
                </p>
            </div>

            <h2>Multi-layered Authentication</h2>
            <p>
                UAIP treats security as its highest priority because allowing an AI agent to control physical world actuators requires extreme safety nets.
            </p>

            <h3>1. Hardware Authentication (mTLS / X.509)</h3>
            <p>
                Physical devices authenticate using mutual TLS (mTLS) with certificates issued dynamically by the UAIP Hub acting as a Certificate Authority (CA).
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
                <pre><code className="language-json">{`{
  "device_certificate_issued": {
    "device_id": "device_smartcam_001",
    "certificate": {
      "public_key": "DEVICE_PUBLIC_KEY",
      "signed_by": "uaip_hub_primary_001",
      "security_level": "high",
      "valid_until": "2025-12-31T23:59:59Z"
    }
  }
}`}</code></pre>
            </div>

            <h3>2. AI / App Authentication (OAuth2 / JWT)</h3>
            <p>
                AI agents, web dashboards, and mobile apps authenticate using standard OAuth2 flows. They receive JWT tokens specifying what actions they are allowed to take.
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
                <pre><code className="language-json">{`{
  "ai_authentication": {
    "grant_type": "client_credentials",
    "client_id": "ai_agent_claude_001",
    "client_secret": "AI_SECRET_KEY",
    "scope": "read:devices write:commands admin:manage"
  }
}`}</code></pre>
            </div>

            <h2>Encryption In-Transit</h2>
            <p>
                <strong>TLS 1.3 is mandatory</strong> for all external connections. However, for highly sensitive environments UAIP supports End-to-End Encryption (E2EE) above the transport layer.
            </p>

            <h2>Role-Based Access Control (RBAC)</h2>
            <p>
                When an AI agent requests to control a camera, the Hub validates the agent&#39;s scopes against the device&#39;s permissions.
            </p>

            <ul>
                <li><code>admin</code>: Full system access</li>
                <li><code>operator</code>: Can read/write non-critical commands</li>
                <li><code>ai_agent</code>: Can read everything, but specific writes (e.g. <code>write:commands:critical</code>) are forwarded to a human for approval.</li>
            </ul>

            <p>Next step: Understand how data is structured using the <a href="/docs/messages">Universal Message Format</a>.</p>
        </>
    );
}
