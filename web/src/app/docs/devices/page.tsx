import { Metadata } from "next";

export const metadata: Metadata = {
    title: "Device Management & Discovery",
    description: "Learn how UAIP connects physical hardware."
};

export default function DevicesPage() {
    return (
        <>
            <div className="mb-8">
                <p className="text-cyan-500 font-semibold mb-2">Platform Features</p>
                <h1 className="text-4xl sm:text-5xl font-extrabold tracking-tight text-foreground mb-4">
                    Device Management
                </h1>
                <p className="text-xl text-muted-foreground">
                    Automatic Discovery, OTA Updates, and Health Telemetry monitoring.
                </p>
            </div>

            <h2>Automatic Discovery (mDNS)</h2>
            <p>
                Setting up devices manually is tedious. UAIP implements Zero-configuration networking (Zeroconf/mDNS) to automatically find physical devices connected to the same local network subnet.
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
                <pre><code className="language-text">{`Service Type: _uaip._tcp.local
Service Name: SmartCam-3000._uaip._tcp.local
Port: 8883
TXT Records:
  - model=SmartCam-3000
  - manufacturer=Acme
  - version=1.0
  - capabilities=video,motion,pan_tilt`}</code></pre>
            </div>

            <p>
                Once discovered, the Hub sends a <strong>Challenge response</strong> to register the device securely and issue a certificate.
            </p>

            <h2>The Device Registry</h2>
            <p>
                The Registry acts as a Real-Time state representation of the physical world. It maps exactly what a device is and what it can do.
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
                <pre><code className="language-json">{`{
  "device_id": "device_smartcam_001",
  "status": "online",
  "last_seen": "2024-12-12T10:29:45Z",
  "capabilities": ["video_stream", "motion_detection", "pan_tilt"],
  "health": {
    "uptime_hours": 720,
    "temperature": 42,
    "errors_24h": 0
  }
}`}</code></pre>
            </div>

            <h2>Over-The-Air (OTA) Updates</h2>
            <p>
                You can broadcast firmware updates seamlessly to fleets of devices through the Hub. The Hub handles the rollout, checksum validations, and automated rollbacks if a boot failure occurs.
            </p>

            <div className="my-6 rounded-xl border border-border bg-muted p-4 overflow-x-auto text-sm text-foreground">
                <pre><code className="language-json">{`{
  "firmware_update": {
    "update_id": "update_fw_2.1.5",
    "target_devices": ["device_smartcam_001", "device_smartcam_002"],
    "firmware": {
      "version": "2.1.5",
      "url": "https://hub.local/firmware/smartcam_2.1.5.bin",
      "checksum": "sha256:abcdef123456...",
      "signature": "RSA_SIGNATURE_HERE"
    },
    "rollback": {
      "enabled": true,
      "conditions": ["boot_failure", "health_check_failure"]
    }
  }
}`}</code></pre>
            </div>

        </>
    );
}
