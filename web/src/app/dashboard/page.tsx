"use client"

import { useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { Bot, Film, Server, Workflow } from "lucide-react"

import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import api, { getApiErrorMessage } from "@/lib/api"
import { toast } from "sonner"
import type {
    AgentListResponse,
    DeviceInfo,
    DeviceListResponse,
    HealthCheckResponse,
    MediaListResponse,
    WorkflowListResponse,
} from "@/types/api"

type DashboardStats = {
    totalDevices: number
    onlineDevices: number
    aiAgents: number
    workflows: number
    mediaAssets: number
}

export default function DashboardPage() {
    const [stats, setStats] = useState<DashboardStats>({
        totalDevices: 0,
        onlineDevices: 0,
        aiAgents: 0,
        workflows: 0,
        mediaAssets: 0,
    })
    const [recentDevices, setRecentDevices] = useState<DeviceInfo[]>([])
    const [health, setHealth] = useState<HealthCheckResponse | null>(null)
    const [isLoading, setIsLoading] = useState(true)

    useEffect(() => {
        const fetchDashboardData = async () => {
            try {
                const [devicesResponse, agentsResponse, workflowsResponse, mediaResponse, healthResponse] = await Promise.all([
                    api.get<DeviceListResponse>("/api/v1/devices"),
                    api.get<AgentListResponse>("/api/v1/ai/agents"),
                    api.get<WorkflowListResponse>("/api/v1/automation/workflows"),
                    api.get<MediaListResponse>("/api/v1/media"),
                    api.get<HealthCheckResponse>("/api/v1/system/health"),
                ])

                const devices = devicesResponse.data.devices ?? []

                setStats({
                    totalDevices: devicesResponse.data.total ?? devices.length,
                    onlineDevices: devices.filter((device) => device.status === "online").length,
                    aiAgents: agentsResponse.data.total ?? agentsResponse.data.agents.length,
                    workflows: workflowsResponse.data.total ?? workflowsResponse.data.workflows.length,
                    mediaAssets: mediaResponse.data.total ?? mediaResponse.data.media_files.length,
                })
                setRecentDevices(devices.slice(0, 5))
                setHealth(healthResponse.data)
            } catch (error) {
                toast.error(getApiErrorMessage(error, "Failed to load dashboard data"))
            } finally {
                setIsLoading(false)
            }
        }

        fetchDashboardData()
    }, [])

    const container: Variants = {
        hidden: { opacity: 0 },
        show: {
            opacity: 1,
            transition: {
                staggerChildren: 0.1
            }
        }
    }

    const itemVariant: Variants = {
        hidden: { opacity: 0, y: 20 },
        show: { opacity: 1, y: 0, transition: { type: "spring", stiffness: 300, damping: 24 } }
    }

    return (
        <div className="p-8 space-y-8 bg-background/50 min-h-full">
            <motion.div
                initial={{ opacity: 0, y: -20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.5, ease: "easeOut" }}
                className="flex items-center justify-between space-y-2"
            >
                <h2 className="text-4xl font-extrabold tracking-tight text-gradient">Dashboard</h2>
            </motion.div>

            <motion.div variants={container} initial="hidden" animate="show" className="grid gap-6 md:grid-cols-2 lg:grid-cols-4">
                <motion.div variants={itemVariant}>
                    <Card className="h-full">
                        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                            <CardTitle className="text-sm font-medium text-muted-foreground">Registered Devices</CardTitle>
                            <div className="p-2 bg-violet-500/10 rounded-lg">
                                <Server className="h-4 w-4 text-violet-500" />
                            </div>
                        </CardHeader>
                        <CardContent>
                            <div className="text-3xl font-bold text-foreground">{isLoading ? "-" : stats.totalDevices}</div>
                            <p className="text-xs text-muted-foreground mt-1">{stats.onlineDevices} online right now</p>
                        </CardContent>
                    </Card>
                </motion.div>
                <motion.div variants={itemVariant}>
                    <Card className="h-full">
                        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                            <CardTitle className="text-sm font-medium text-muted-foreground">AI Agents</CardTitle>
                            <div className="p-2 bg-cyan-500/10 rounded-lg">
                                <Bot className="h-4 w-4 text-cyan-500" />
                            </div>
                        </CardHeader>
                        <CardContent>
                            <div className="text-3xl font-bold text-foreground">{isLoading ? "-" : stats.aiAgents}</div>
                            <p className="text-xs text-muted-foreground mt-1">Registered orchestration agents</p>
                        </CardContent>
                    </Card>
                </motion.div>
                <motion.div variants={itemVariant}>
                    <Card className="h-full">
                        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                            <CardTitle className="text-sm font-medium text-muted-foreground">Workflows</CardTitle>
                            <div className="p-2 bg-amber-500/10 rounded-lg">
                                <Workflow className="h-4 w-4 text-amber-500" />
                            </div>
                        </CardHeader>
                        <CardContent>
                            <div className="text-3xl font-bold text-foreground">{isLoading ? "-" : stats.workflows}</div>
                            <p className="text-xs text-muted-foreground mt-1">Automation pipelines available</p>
                        </CardContent>
                    </Card>
                </motion.div>
                <motion.div variants={itemVariant}>
                    <Card className="h-full">
                        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                            <CardTitle className="text-sm font-medium text-muted-foreground">Media Assets</CardTitle>
                            <div className="p-2 bg-rose-500/10 rounded-lg">
                                <Film className="h-4 w-4 text-rose-500" />
                            </div>
                        </CardHeader>
                        <CardContent>
                            <div className="text-3xl font-bold text-foreground">{isLoading ? "-" : stats.mediaAssets}</div>
                            <p className="text-xs text-muted-foreground mt-1">Items in the media library</p>
                        </CardContent>
                    </Card>
                </motion.div>
            </motion.div>

            <motion.div
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.5, delay: 0.3 }}
                className="grid gap-6 md:grid-cols-2 lg:grid-cols-7"
            >
                <Card className="col-span-4">
                    <CardHeader>
                        <CardTitle className="text-xl">Recent Devices</CardTitle>
                        <CardDescription>Recently registered or active devices in the fleet.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <div className="space-y-4">
                            {isLoading ? (
                                <div className="flex justify-center p-4">Loading...</div>
                            ) : recentDevices.length === 0 ? (
                                <p className="text-sm text-muted-foreground text-center py-4">No devices found.</p>
                            ) : (
                                recentDevices.map((device, i) => (
                                    <motion.div
                                        initial={{ opacity: 0, x: -10 }}
                                        animate={{ opacity: 1, x: 0 }}
                                        transition={{ delay: 0.1 * i }}
                                        key={device.device_id}
                                        className="flex items-center justify-between p-3 rounded-xl hover:bg-white/5 transition-colors border border-transparent hover:border-white/5"
                                    >
                                        <div className="flex items-center space-x-4">
                                            <Avatar className="h-10 w-10 border border-white/10 shadow-sm">
                                                <AvatarFallback className="bg-gradient-to-br from-indigo-500/20 to-purple-500/20 text-indigo-200">
                                                    {device.device_id[0]?.toUpperCase() || "?"}
                                                </AvatarFallback>
                                            </Avatar>
                                            <div className="space-y-1">
                                                <p className="text-sm font-semibold leading-none">{device.device_id}</p>
                                                <p className="text-xs text-muted-foreground">{device.device_type}</p>
                                            </div>
                                        </div>
                                        <div className="flex items-center space-x-4">
                                            <div className={`text-xs px-2.5 py-1 rounded-full font-medium ${device.status === "online" ? "bg-emerald-500/10 text-emerald-400 border border-emerald-500/20" : "bg-white/5 text-muted-foreground border border-white/10"}`}>
                                                {device.status}
                                            </div>
                                        </div>
                                    </motion.div>
                                ))
                            )}
                        </div>
                    </CardContent>
                </Card>
                <Card className="col-span-3">
                    <CardHeader>
                        <CardTitle className="text-xl">System Health</CardTitle>
                        <CardDescription>Backend service dependency status.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <div className="space-y-5">
                            {health?.dependencies.map((dependency) => (
                                <div key={dependency.name} className="flex items-center justify-between p-2">
                                    <div className="flex items-center space-x-3">
                                        <div className="relative flex h-3 w-3">
                                            {dependency.status === "healthy" && (
                                                <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-emerald-400 opacity-75"></span>
                                            )}
                                            <span className={`relative inline-flex rounded-full h-3 w-3 ${dependency.status === "healthy" ? "bg-emerald-500" : "bg-amber-500"}`}></span>
                                        </div>
                                        <span className="text-sm font-medium">{dependency.name}</span>
                                    </div>
                                    <span className="text-xs font-semibold px-2 py-1 rounded-full bg-white/5 text-muted-foreground border border-white/5">
                                        {dependency.status}
                                    </span>
                                </div>
                            ))}
                            <div className="mt-6 rounded-xl border border-white/5 bg-black/20 p-4 text-xs text-muted-foreground flex justify-between items-center">
                                <div className="space-y-1 mt-0">
                                    <div className="font-semibold text-foreground">Core Status</div>
                                    <div>{health?.status ?? "unknown"}</div>
                                </div>
                                <div className="space-y-1 mt-0 text-right">
                                    <div className="font-semibold text-foreground">Version</div>
                                    <div>{health?.version ?? "-"}</div>
                                </div>
                                <div className="space-y-1 mt-0 text-right">
                                    <div className="font-semibold text-foreground">Uptime</div>
                                    <div>{health ? `${Math.floor(health.uptime_seconds / 60)} min` : "-"}</div>
                                </div>
                            </div>
                        </div>
                    </CardContent>
                </Card>
            </motion.div>
        </div>
    )
}
