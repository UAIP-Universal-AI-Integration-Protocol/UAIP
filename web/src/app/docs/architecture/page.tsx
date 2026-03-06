import { Metadata } from "next";

export const metadata: Metadata = {
    title: "Architecture",
    description: "Deep dive into the UAIP Core Hub."
};

export default function ArchitecturePage() {
    return (
        <>
            <div className="mb-8">
                <p className="text-cyan-500 font-semibold mb-2">Core Protocol</p>
                <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-white mb-4">
                    Hub Architecture
                </h1>
                <p className="text-xl text-muted-foreground">
                    Understanding the decoupled layers of the UAIP Hub (written in highly concurrent Rust).
                </p>
            </div>

            <h2>The Three Layers</h2>
            <p>
                UAIP acts as a middleware between high-level intelligence (AI) and low-level firmware (Devices). It is separated into three distinct planes:
            </p>
            <ol>
                <li><strong>The Application Plane (Northbound)</strong>: Where AI Models, Users, and the Web UI live.</li>
                <li><strong>The Core Hub Plane</strong>: The brain of the operation, handling Auth, Routing, Registry, and Security.</li>
                <li><strong>The Adapter Plane (Southbound)</strong>: Protocol-specific workers (MQTT, WebRTC, HTTP, OPC UA) that translate standard UAIP JSON into hardware-specific binary bytes.</li>
            </ol>

            <h2>Deep Dive into the Core Hub</h2>
            <p>
                The Hub is constructed from several isolated crates inside the Rust workspace:
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted/50 p-4 overflow-x-auto text-sm text-foreground font-mono">
                <pre>{`UAIP Hub
|- Authentication Layer (JWT + X.509 + RBAC)
|- Routing Layer (Priority Queue + QoS)
|- Registry Layer (Discovery + Health + Capability mapping)
|- Adapter Layer (HTTP, MQTT, OPC UA, Modbus, WebRTC)
|- Observability (Metrics + Logging + Health checks)`}</pre>
            </div>

            <h3>Authentication Layer</h3>
            <p>
                It enforces zero-trust architecture. Devices use heavy Public Key Infrastructure (mTLS, X.509 certificates) while lightweight App/AI clients can use OAuth2/JWT.
            </p>

            <h3>Routing Layer</h3>
            <p>
                Built around a high-performance Priority Queue. A message from an AI agent to stop an industrial robot arm (Critical priority) will jump ahead of telemetry data indicating room temperature (Low priority).
            </p>

            <h3>Registry Layer</h3>
            <p>
                Maintains real-time state. Devices announce presence via mDNS (<code>_uaip._tcp.local</code>). The registry catalogs their <em>Capabilities</em> (e.g., this device has a 1080p camera and a motion sensor). AIs can query the registry to understand the physical environment&#39;s capabilities without knowing the underlying hardware models.
            </p>
        </>
    );
}
