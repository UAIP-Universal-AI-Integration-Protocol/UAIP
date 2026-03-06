import { Metadata } from "next";

export const metadata: Metadata = {
  title: "Introduction",
  description: "Vision and objectives behind UAIP."
};

export default function IntroPage() {
  return (
    <>
      <div className="mb-8">
        <p className="text-cyan-500 font-semibold mb-2">Get started</p>
        <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-foreground mb-4">
          Introduction to UAIP
        </h1>
        <p className="text-xl text-muted-foreground">
          Universal AI Integration Protocol (UAIP) is an open-source standard for connecting AI applications to physical devices securely.
        </p>
      </div>

      <h2>The Problem</h2>
      <p>
        Currently, connecting an AI to physical devices or an IoT ecosystem requires:
      </p>
      <ul>
        <li>Different protocols for every type of device.</li>
        <li>Complex, manual configuration steps.</li>
        <li>Zero standardization regarding security.</li>
        <li>No centralized, intelligent orchestration.</li>
      </ul>

      <h2>The UAIP Solution</h2>
      <p>
        Using UAIP, AI applications (like Claude, ChatGPT, or local agents) can seamlessly connect to physical environments. The protocol allows any AI to:
      </p>
      <ul>
        <li><strong>Discover</strong> automatically all compatible devices inside a network.</li>
        <li><strong>Authenticate</strong> securely with each device using mTLS and JWT.</li>
        <li><strong>Control</strong> and <strong>monitor</strong> hardware via a unified API format.</li>
        <li><strong>Orchestrate</strong> complex multi-device scenarios intelligently.</li>
      </ul>

      <p>
        Think of UAIP like a USB-C port for AI applications. Just as USB-C provides a standardized way to connect electronic devices, UAIP provides a standardized blueprint to connect Autonomous Agents to the real world.
      </p>

      <h2>Global Architecture Concept</h2>
      <p>
        The platform relies on a three-tier architecture ensuring decoupled communication scaling from cloud models down to local sensors.
      </p>

      <div className="my-8 rounded-xl border border-border bg-muted/50 p-6 overflow-x-auto text-sm text-foreground font-mono">
        <pre>{`
┌─────────────────────────────────────────────────────────────┐
│                    APPLICATION LAYER                        │
│  ┌─────────────┐  ┌─────────────┐  ┌──────────────────┐     │
│  │  AI Models  │  │  Dashboards │  │  User Apps       │     │
│  └─────────────┘  └─────────────┘  └──────────────────┘     │
└─────────────────────────────────────────────────────────────┘
                             ↕
┌─────────────────────────────────────────────────────────────┐
│                    UAIP HUB (Core)                          │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  Auth Manager            │  Device Registry          │   │
│  ├──────────────────────────────────────────────────────┤   │
│  │  Message Router          │  Priority Queue           │   │
│  ├──────────────────────────────────────────────────────┤   │
│  │  Security Layer          │  Encryption Engine        │   │
│  ├──────────────────────────────────────────────────────┤   │
│  │  AI Orchestrator         │  Rule Engine              │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                             ↕
┌─────────────────────────────────────────────────────────────┐
│                    ADAPTERS LAYER                           │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌─────────┐    │
│  │ MQTT   │ │ Zigbee │ │ HTTP   │ │ OPC-UA │ │ WebRTC  │    │
│  └────────┘ └────────┘ └────────┘ └────────┘ └─────────┘    │
└─────────────────────────────────────────────────────────────┘
                             ↕
┌─────────────────────────────────────────────────────────────┐
│                    PHYSICAL DEVICES                         │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌─────────┐    │
│  │Sensors │ │Cameras │ │Robots  │ │ Audio  │ │Actuators│    │
│  └────────┘ └────────┘ └────────┘ └────────┘ └─────────┘    │
└─────────────────────────────────────────────────────────────┘
        `}</pre>
      </div>

      <p>
        Ready to start building? Navigate to the <a href="/docs/getting-started">Quickstart guide</a> to install your first Hub.
      </p>
    </>
  );
}
