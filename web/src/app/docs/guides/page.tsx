import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { CodeBlock } from "@/components/code-block";

const flow = `1) Authenticate user or agent
2) Register device and capabilities
3) Route command with QoS + priority
4) Observe telemetry and metrics`;

const ws = `const socket = new WebSocket("ws://localhost:8443/ws/devices");
socket.onmessage = (event) => {
  console.log("device-event", event.data);
};`;

export default function DocsGuidesPage() {
  return (
    <section className="space-y-6">
      <div className="space-y-3">
        <Badge variant="outline">Guides</Badge>
        <h1 className="text-3xl font-semibold">Integration playbooks</h1>
        <p className="max-w-3xl text-muted-foreground">
          Production teams usually start with a single flow, then scale into scenarios, automation rules, and adapter
          specific pipelines.
        </p>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Guide 1: Baseline command flow</CardTitle>
        </CardHeader>
        <CardContent>
          <CodeBlock code={flow} />
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Guide 2: Realtime channel with WebSocket</CardTitle>
        </CardHeader>
        <CardContent>
          <CodeBlock code={ws} />
        </CardContent>
      </Card>
    </section>
  );
}
