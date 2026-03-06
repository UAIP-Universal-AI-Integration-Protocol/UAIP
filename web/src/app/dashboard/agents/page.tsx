import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Terminal, Activity, Key, BrainCircuit } from "lucide-react";

export default function AgentsPage() {
    const agents = [
        { id: "ai_agent_claude_001", name: "Claude 4.5 Orchestrator", role: "admin", status: "active", sessions: 12, memory: "1.2GB" },
        { id: "ai_agent_vision_002", name: "Vision Analytics Bot", role: "operator", status: "active", sessions: 4, memory: "800MB" },
        { id: "ai_agent_security_001", name: "Security Sentinel", role: "admin", status: "idle", sessions: 0, memory: "450MB" },
        { id: "ai_agent_maintenance", name: "Predictive Maintenance", role: "operator", status: "offline", sessions: 0, memory: "---" },
    ];

    return (
        <div className="space-y-6 lg:space-y-8 animate-reveal">
            <div>
                <h1 className="text-3xl font-bold tracking-tight mb-2 text-foreground">AI Agents</h1>
                <p className="text-muted-foreground text-sm">Monitor and configure registered AI models acting within the network.</p>
            </div>

            <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
                {agents.map((agent) => (
                    <Card key={agent.id} className="glass-card border-none shadow-sm relative group hover:-translate-y-1 transition-all duration-300">
                        {/* Glowing top border based on status */}
                        <div className={`absolute top-0 left-0 right-0 h-1 ${agent.status === 'active' ? 'bg-gradient-to-r from-emerald-500 to-teal-400' :
                                agent.status === 'idle' ? 'bg-gradient-to-r from-amber-500 to-orange-400' :
                                    'bg-gradient-to-r from-neutral-500 to-neutral-400'
                            }`} />

                        <CardHeader className="pb-4">
                            <div className="flex justify-between items-start">
                                <div className="p-3 rounded-xl bg-primary/10 text-primary">
                                    <BrainCircuit className="w-5 h-5" />
                                </div>
                                <div className={`px-2.5 py-1 rounded-full text-[10px] uppercase tracking-wider font-semibold ${agent.status === 'active' ? 'bg-emerald-500/10 text-emerald-500' :
                                        agent.status === 'idle' ? 'bg-amber-500/10 text-amber-500' :
                                            'bg-neutral-500/10 text-neutral-500'
                                    }`}>
                                    {agent.status}
                                </div>
                            </div>
                            <CardTitle className="text-lg font-bold mt-4 text-foreground">{agent.name}</CardTitle>
                            <p className="font-mono text-xs text-muted-foreground">{agent.id}</p>
                        </CardHeader>
                        <CardContent>
                            <div className="grid grid-cols-2 gap-4 mt-2">
                                <div className="flex items-center gap-2">
                                    <Key className="w-4 h-4 text-muted-foreground" />
                                    <span className="text-sm font-medium capitalize text-foreground">{agent.role}</span>
                                </div>
                                <div className="flex items-center gap-2">
                                    <Activity className="w-4 h-4 text-muted-foreground" />
                                    <span className="text-sm font-medium text-foreground">{agent.sessions} Active</span>
                                </div>
                                <div className="flex items-center gap-2 col-span-2">
                                    <Terminal className="w-4 h-4 text-muted-foreground" />
                                    <span className="text-sm font-medium text-foreground">Allocated RAM: {agent.memory}</span>
                                </div>
                            </div>

                            <div className="mt-6 flex gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                                <button className="flex-1 py-1.5 text-xs font-semibold rounded-lg bg-black/5 dark:bg-white/10 hover:bg-black/10 dark:hover:bg-white/20 transition-colors">
                                    View Logs
                                </button>
                                <button className="flex-1 py-1.5 text-xs font-semibold rounded-lg bg-primary text-primary-foreground hover:bg-primary/90 transition-colors">
                                    Manage
                                </button>
                            </div>
                        </CardContent>
                    </Card>
                ))}

                {/* Add New Agent Card */}
                <Card className="glass-card border-dashed border-2 border-border/50 shadow-none flex flex-col items-center justify-center p-6 text-muted-foreground hover:bg-black/5 dark:hover:bg-white/5 hover:text-foreground transition-colors cursor-pointer group">
                    <div className="p-4 rounded-full bg-black/5 dark:bg-white/5 group-hover:bg-primary/10 group-hover:text-primary transition-colors mb-4">
                        <Terminal className="w-6 h-6" />
                    </div>
                    <span className="font-semibold">Register New Agent</span>
                    <span className="text-xs text-center mt-2 max-w-[200px]">Generate OAuth credentials for a new AI model</span>
                </Card>
            </div>
        </div>
    );
}
