import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

const faqs = [
  {
    q: "Do I need all infrastructure services in development?",
    a: "For full behavior you should run Postgres, Redis, and NATS using the quick-start scripts."
  },
  {
    q: "Where is the API contract defined?",
    a: "The source of truth is `docs/api/openapi.yaml`, which can generate Redoc and Swagger output."
  },
  {
    q: "Can UAIP handle industrial protocols?",
    a: "Yes. UAIP includes Modbus and OPC UA adapters along with MQTT, HTTP, WebSocket, and WebRTC."
  },
  {
    q: "How should I run quality checks before a PR?",
    a: "Run `cargo fmt`, `cargo clippy -- -D warnings`, and affected tests before opening a pull request."
  }
];

export default function DocsFaqPage() {
  return (
    <section className="space-y-6">
      <div className="space-y-3">
        <Badge variant="outline">FAQ</Badge>
        <h1 className="text-3xl font-semibold">Common questions</h1>
      </div>

      <div className="space-y-4">
        {faqs.map((item) => (
          <Card key={item.q}>
            <CardHeader>
              <CardTitle className="text-lg">{item.q}</CardTitle>
            </CardHeader>
            <CardContent>
              <p className="text-muted-foreground">{item.a}</p>
            </CardContent>
          </Card>
        ))}
      </div>
    </section>
  );
}
