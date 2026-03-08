"use client"

import { useEffect, useMemo, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { Activity, Bot, Database, HardDrive, RefreshCw, Server, User } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { toast } from "sonner"
import type {
    AgentListResponse,
    DeviceListResponse,
    HealthCheckResponse,
    MediaListResponse,
    UserListResponse,
} from "@/types/api"

type ActivityItem = {
    id: string
    category: string
    title: string
    subtitle: string
    timestamp: string
}

function formatDate(value: string) {
    return new Date(value).toLocaleString()
}

export default function ActivityPage() {
    const [health, setHealth] = useState<HealthCheckResponse | null>(null)
    const [activities, setActivities] = useState<ActivityItem[]>([])
    const [isLoading, setIsLoading] = useState(true)

    const refresh = async () => {
        setIsLoading(true)
        try {
            const [healthResponse, devicesResponse, usersResponse, agentsResponse, mediaResponse] = await Promise.all([
                api.get<HealthCheckResponse>("/api/v1/system/health"),
                api.get<DeviceListResponse>("/api/v1/devices"),
                api.get<UserListResponse>("/api/v1/users"),
                api.get<AgentListResponse>("/api/v1/ai/agents"),
                api.get<MediaListResponse>("/api/v1/media"),
            ])

            const nextHealth = healthResponse.data
            const nextActivities: ActivityItem[] = [
                {
                    id: "system-health",
                    category: "system",
                    title: `Hub health is ${nextHealth.status}`,
                    subtitle: `Version ${nextHealth.version}`,
                    timestamp: nextHealth.timestamp,
                },
                ...nextHealth.dependencies.map((dependency) => ({
                    id: `dep-${dependency.name}`,
                    category: "dependency",
                    title: `${dependency.name} is ${dependency.status}`,
                    subtitle: dependency.message ?? "Dependency check completed",
                    timestamp: nextHealth.timestamp,
                })),
                ...devicesResponse.data.devices.slice(0, 8).map((device) => ({
                    id: `device-${device.device_id}`,
                    category: "device",
                    title: `${device.device_id} is ${device.status}`,
                    subtitle: `${device.name} - ${device.device_type}`,
                    timestamp: device.last_seen ?? nextHealth.timestamp,
                })),
                ...usersResponse.data.users.slice(0, 8).map((userInfo) => ({
                    id: `user-${userInfo.id}`,
                    category: "user",
                    title: `${userInfo.name} account is ${userInfo.active ? "active" : "inactive"}`,
                    subtitle: userInfo.email,
                    timestamp: userInfo.last_login ?? userInfo.created_at,
                })),
                ...agentsResponse.data.agents.slice(0, 8).map((agent) => ({
                    id: `agent-${agent.id}`,
                    category: "agent",
                    title: `Agent ${agent.name} registered`,
                    subtitle: `${agent.provider} - ${agent.agent_type}`,
                    timestamp: agent.registered_at,
                })),
                ...mediaResponse.data.media_files.slice(0, 8).map((media) => ({
                    id: `media-${media.id}`,
                    category: "media",
                    title: `${media.filename} uploaded`,
                    subtitle: `${media.media_type} - ${media.status}`,
                    timestamp: media.uploaded_at,
                })),
            ]

            nextActivities.sort((left, right) => right.timestamp.localeCompare(left.timestamp))
            setHealth(nextHealth)
            setActivities(nextActivities)
        } catch (error) {
            setActivities([])
            setHealth(null)
            toast.error(getApiErrorMessage(error, "Failed to load activity"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refresh()
    }, [])

    const summary = useMemo(() => ({
        system: activities.filter((item) => item.category === "system" || item.category === "dependency").length,
        devices: activities.filter((item) => item.category === "device").length,
        users: activities.filter((item) => item.category === "user").length,
        agents: activities.filter((item) => item.category === "agent").length,
    }), [activities])

    const iconByCategory = {
        system: Activity,
        dependency: Database,
        device: Server,
        user: User,
        agent: Bot,
        media: HardDrive,
    } as const

    const containerVariants: Variants = {
        hidden: { opacity: 0 },
        show: {
            opacity: 1,
            transition: { staggerChildren: 0.1 }
        }
    }

    const itemVariants: Variants = {
        hidden: { opacity: 0, y: 20 },
        show: { opacity: 1, y: 0, transition: { type: "spring", stiffness: 300, damping: 24 } }
    }

    return (
        <motion.div
            initial="hidden"
            animate="show"
            variants={containerVariants}
            className="p-8 space-y-8 bg-background/50 min-h-full"
        >
            <motion.div variants={itemVariants} className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
                <div>
                    <h1 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">Global Activity</h1>
                    <p className="text-muted-foreground mt-2">
                        Derived activity feed built from health, users, agents, devices and media endpoints.
                    </p>
                </div>
                <Button variant="outline" onClick={refresh} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-4 md:grid-cols-4">
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm">System</CardTitle>
                    </CardHeader>
                    <CardContent className="text-2xl font-semibold">{summary.system}</CardContent>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm">Devices</CardTitle>
                    </CardHeader>
                    <CardContent className="text-2xl font-semibold">{summary.devices}</CardContent>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm">Users</CardTitle>
                    </CardHeader>
                    <CardContent className="text-2xl font-semibold">{summary.users}</CardContent>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm">Agents</CardTitle>
                    </CardHeader>
                    <CardContent className="text-2xl font-semibold">{summary.agents}</CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card>
                    <CardHeader className="border-b border-white/5 pb-4">
                        <CardTitle className="text-lg">Recent Events</CardTitle>
                    </CardHeader>
                    <CardContent className="p-0">
                        <div className="divide-y divide-white/5">
                            {activities.length === 0 && !isLoading ? (
                                <div className="p-6 text-sm text-muted-foreground">
                                    No activity available from the current backend data sources.
                                </div>
                            ) : (
                                activities.slice(0, 24).map((activity) => {
                                    const Icon = iconByCategory[activity.category as keyof typeof iconByCategory] ?? Activity

                                    return (
                                        <div key={activity.id} className="p-4 sm:px-6 flex items-start gap-4">
                                            <div className="p-2 rounded-xl shrink-0 bg-primary/10 text-primary">
                                                <Icon className="w-5 h-5" />
                                            </div>
                                            <div className="flex-1 min-w-0">
                                                <h4 className="font-semibold text-sm text-foreground">{activity.title}</h4>
                                                <div className="flex flex-wrap items-center gap-2 mt-1 text-xs text-muted-foreground">
                                                    <span className="uppercase tracking-wider">{activity.category}</span>
                                                    <span>{activity.subtitle}</span>
                                                    <span>{formatDate(activity.timestamp)}</span>
                                                </div>
                                            </div>
                                        </div>
                                    )
                                })
                            )}
                        </div>
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card>
                    <CardHeader>
                        <CardTitle>System Snapshot</CardTitle>
                    </CardHeader>
                    <CardContent className="grid gap-2 text-sm text-muted-foreground">
                        <div>Status: {health?.status ?? "unknown"}</div>
                        <div>Version: {health?.version ?? "-"}</div>
                        <div>Dependencies checked: {health?.dependencies.length ?? 0}</div>
                    </CardContent>
                </Card>
            </motion.div>
        </motion.div>
    )
}
