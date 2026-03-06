import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Activity, Shield, Terminal, ArrowRight, User } from "lucide-react";

export default function ActivityPage() {
    const activities = [
        { id: 1, type: "system", title: "System Boot sequence initiated", time: "2 mins ago", icon: Activity, color: "text-blue-500", bg: "bg-blue-500/10" },
        { id: 2, type: "agent", title: "Agent 'Claude 4.5 Orchestrator' registered", time: "15 mins ago", icon: Terminal, color: "text-emerald-500", bg: "bg-emerald-500/10" },
        { id: 3, type: "security", title: "Failed authentication attempt (IP: 192.168.1.45)", time: "1 hour ago", icon: Shield, color: "text-red-500", bg: "bg-red-500/10" },
        { id: 4, type: "user", title: "Admin User updated security settings", time: "2 hours ago", icon: User, color: "text-purple-500", bg: "bg-purple-500/10" },
        { id: 5, type: "agent", title: "Agent 'Vision Analytics Bot' completed task", time: "3 hours ago", icon: Terminal, color: "text-emerald-500", bg: "bg-emerald-500/10" },
        { id: 6, type: "system", title: "Database backup completed successfully", time: "5 hours ago", icon: Activity, color: "text-blue-500", bg: "bg-blue-500/10" },
    ];

    return (
        <div className="space-y-6 lg:space-y-8 animate-reveal">
            <div className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
                <div>
                    <h1 className="text-3xl font-bold tracking-tight mb-2 text-foreground">Global Activity Log</h1>
                    <p className="text-muted-foreground text-sm">Monitor all events across your UAIP Hub in real-time.</p>
                </div>
                <div className="flex gap-2">
                    <button className="px-3 py-1.5 text-xs font-semibold rounded-lg bg-black/5 dark:bg-white/10 text-foreground hover:bg-black/10 dark:hover:bg-white/20 transition-colors">
                        Export Logs
                    </button>
                </div>
            </div>

            <Card className="glass-card border-none shadow-sm overflow-hidden">
                <CardHeader className="border-b border-border/40 pb-4">
                    <CardTitle className="text-lg">Recent Events</CardTitle>
                </CardHeader>
                <CardContent className="p-0">
                    <div className="divide-y divide-border/40">
                        {activities.map((activity) => (
                            <div key={activity.id} className="p-4 sm:px-6 flex items-start sm:items-center gap-4 hover:bg-black/5 dark:hover:bg-white/5 transition-colors cursor-default group">
                                <div className={`p-2 rounded-xl shrink-0 ${activity.bg} ${activity.color}`}>
                                    <activity.icon className="w-5 h-5" />
                                </div>

                                <div className="flex-1 min-w-0">
                                    <h4 className="font-semibold text-sm text-foreground truncate">{activity.title}</h4>
                                    <div className="flex items-center gap-2 mt-1">
                                        <span className={`text-[10px] uppercase tracking-wider font-bold ${activity.color}`}>
                                            {activity.type}
                                        </span>
                                        <span className="text-xs text-muted-foreground">•</span>
                                        <span className="text-xs text-muted-foreground">{activity.time}</span>
                                    </div>
                                </div>

                                <button className="p-2 rounded-lg text-muted-foreground opacity-0 group-hover:opacity-100 hover:bg-black/10 dark:hover:bg-white/10 transition-all shrink-0">
                                    <ArrowRight className="w-4 h-4" />
                                </button>
                            </div>
                        ))}
                    </div>
                </CardContent>
            </Card>
        </div>
    );
}
