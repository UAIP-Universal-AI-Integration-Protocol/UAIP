export type DocsEntry = {
  title: string;
  href: string;
  description: string;
};

export const docsNavigation: DocsEntry[] = [
  // Get Started
  {
    title: "Introduction",
    href: "/docs",
    description: "Vision and objectives behind UAIP."
  },
  {
    title: "Quickstart",
    href: "/docs/getting-started",
    description: "Configure your first device and AI agent."
  },

  // Core Protocol
  {
    title: "Architecture",
    href: "/docs/architecture",
    description: "Understand the Hub Core, Adapters, and Devices."
  },
  {
    title: "Security & Auth",
    href: "/docs/security",
    description: "Certificates, mTLS, JWT, and RBAC."
  },
  {
    title: "Message Formats",
    href: "/docs/messages",
    description: "Universal payload structure for routing."
  },

  // Platform Features
  {
    title: "Device Management",
    href: "/docs/devices",
    description: "Auto-discovery, OTA, Health checks, and Registry."
  },
  {
    title: "AI Integration",
    href: "/docs/ai-integration",
    description: "Connect Claude, ChatGPT, and local agents."
  },

  // Reference
  {
    title: "API Reference",
    href: "/docs/api",
    description: "REST & WebSocket endpoints for the Hub."
  },
  {
    title: "FAQ",
    href: "/docs/faq",
    description: "Common questions and troubleshooting."
  }
];
