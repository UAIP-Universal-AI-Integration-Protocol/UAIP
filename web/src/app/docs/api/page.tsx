import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { CodeBlock } from "@/components/code-block";

const loginRequest = `curl -X POST http://localhost:8443/api/v1/auth/login \\
  -H "Content-Type: application/json" \\
  -d '{
    "grant_type": "client_credentials",
    "client_id": "admin@uaip.io",
    "client_secret": "password123"
  }'`;

const deviceCommand = `curl -X POST http://localhost:8443/api/v1/devices/device-01/command \\
  -H "Authorization: Bearer <token>" \\
  -H "Content-Type: application/json" \\
  -d '{
    "command": "reboot",
    "priority": 8,
    "qos": 1
  }'`;

const endpoints = [
  { method: "POST", path: "/api/v1/auth/login", domain: "Authentication" },
  { method: "GET", path: "/api/v1/devices", domain: "Devices" },
  { method: "POST", path: "/api/v1/devices/{deviceId}/command", domain: "Devices" },
  { method: "POST", path: "/api/v1/messages", domain: "Messages" },
  { method: "POST", path: "/api/v1/scenarios/execute", domain: "Scenarios" },
  { method: "GET", path: "/api/v1/system/health", domain: "System" },
  { method: "WS", path: "/ws/devices", domain: "Realtime" }
];

export default function DocsApiPage() {
  return (
    <section className="space-y-6">
      <div className="space-y-3">
        <Badge variant="outline">API</Badge>
        <h1 className="text-3xl font-semibold">Reference by capability</h1>
        <p className="max-w-3xl text-muted-foreground">
          The canonical spec is `docs/api/openapi.yaml`. Use this page as a fast map before diving into the full spec.
        </p>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Core endpoints</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <table className="w-full min-w-[560px] text-left text-sm">
              <thead>
                <tr className="border-b">
                  <th className="px-3 py-2 font-medium">Method</th>
                  <th className="px-3 py-2 font-medium">Path</th>
                  <th className="px-3 py-2 font-medium">Domain</th>
                </tr>
              </thead>
              <tbody>
                {endpoints.map((endpoint) => (
                  <tr key={endpoint.path} className="border-b last:border-0">
                    <td className="px-3 py-2 font-mono">{endpoint.method}</td>
                    <td className="px-3 py-2 font-mono text-xs">{endpoint.path}</td>
                    <td className="px-3 py-2">{endpoint.domain}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Authentication example</CardTitle>
        </CardHeader>
        <CardContent>
          <CodeBlock code={loginRequest} />
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Command dispatch example</CardTitle>
        </CardHeader>
        <CardContent>
          <CodeBlock code={deviceCommand} />
        </CardContent>
      </Card>
    </section>
  );
}
