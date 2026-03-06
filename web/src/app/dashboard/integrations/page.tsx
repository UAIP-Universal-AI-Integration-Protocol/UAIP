import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Plug, Zap, Home, Database, Globe, Network, Cpu, Filter } from "lucide-react";

export default function IntegrationsPage() {
    const integrations = [
        { id: 1, name: "HomeAssistant", type: "Automation", desc: "Connect local smart home devices using the Home Assistant WebSocket API.", icon: Home, color: "text-blue-500", bg: "bg-blue-500/10", installed: true },
        { id: 2, name: "Redis PubSub", type: "Data Layer", desc: "High-speed message broker for distributed UAIP Hub architectures.", icon: Database, color: "text-red-500", bg: "bg-red-500/10", installed: true },
        { id: 3, name: "Mosquitto MQTT", type: "IoT Protocol", desc: "Lightweight messaging protocol for small sensors and mobile devices.", icon: Network, color: "text-emerald-500", bg: "bg-emerald-500/10", installed: false },
        { id: 4, name: "Webhooks", type: "API", desc: "Trigger external web services dynamically from Hub Events.", icon: Globe, color: "text-purple-500", bg: "bg-purple-500/10", installed: false },
        { id: 5, name: "Ollama Local Inference", type: "AI Engine", desc: "Run LLMs locally natively wrapped as UAIP compatible agents.", icon: Cpu, color: "text-cyan-500", bg: "bg-cyan-500/10", installed: true },
        { id: 6, name: "OpenAI Connector", type: "AI Engine", desc: "Bridge UAIP with OpenAI's GPT-4 endpoint seamlessly.", icon: Zap, color: "text-foreground", bg: "bg-foreground/10", installed: false },
    ];

    return (
        <div className="space-y-6 lg:space-y-8 animate-reveal">
            <div className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
                <div>
                    <h1 className="text-3xl font-bold tracking-tight mb-2 text-foreground">App Integrations</h1>
                    <p className="text-muted-foreground text-sm">Discover and install adapters to expand your Hub&apos;s capabilities.</p>
                </div>
                <div className="flex gap-2">
                    <button className="flex items-center gap-2 px-4 py-2 bg-black/5 dark:bg-white/5 border border-border/50 hover:bg-black/10 dark:hover:bg-white/10 rounded-xl transition-all shadow-sm text-sm font-semibold">
                        <Filter className="w-4 h-4" />
                        Filters
                    </button>
                    <button className="flex items-center gap-2 px-4 py-2 bg-primary text-primary-foreground rounded-xl hover:bg-primary/90 transition-all shadow-lg shadow-primary/20 text-sm font-semibold">
                        <Plug className="w-4 h-4" />
                        Custom Adapter
                    </button>
                </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                {integrations.map((app) => (
                    <Card key={app.id} className="glass-card border-none shadow-sm hover:shadow-md transition-all group overflow-hidden relative">
                        {/* Decorative background blur on hover */}
                        <div className={`absolute top-0 right-0 w-32 h-32 ${app.bg} blur-[60px] rounded-full opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none -translate-y-1/2 translate-x-1/2`} />

                        <CardHeader className="pb-4 relative z-10">
                            <div className="flex items-start justify-between">
                                <div className={`p-3 rounded-2xl ${app.bg} ${app.color} mb-4 shadow-sm`}>
                                    <app.icon className="w-6 h-6" />
                                </div>
                                {app.installed && (
                                    <span className="px-2.5 py-1 rounded-full bg-emerald-500/10 text-emerald-500 text-[10px] uppercase font-bold tracking-wider">
                                        Installed
                                    </span>
                                )}
                            </div>
                            <CardTitle className="text-lg">{app.name}</CardTitle>
                            <CardDescription className="text-xs font-semibold uppercase tracking-wider mt-1">{app.type}</CardDescription>
                        </CardHeader>
                        <CardContent className="space-y-6 relative z-10">
                            <p className="text-sm text-muted-foreground leading-relaxed h-[40px]">
                                {app.desc}
                            </p>
                            <div className="pt-2">
                                {app.installed ? (
                                    <div className="flex gap-2">
                                        <Button variant="secondary" className="w-full rounded-xl">Configure</Button>
                                        <Button variant="ghost" className="px-3 rounded-xl text-destructive hover:bg-destructive/10 hover:text-destructive">Unlink</Button>
                                    </div>
                                ) : (
                                    <Button className="w-full rounded-xl shadow-lg shadow-primary/20">Install Adapter</Button>
                                )}
                            </div>
                        </CardContent>
                    </Card>
                ))}
            </div>
        </div>
    );
}
