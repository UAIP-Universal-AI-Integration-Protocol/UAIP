"use client"

import { useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { RefreshCw } from "lucide-react"
import {
    Bar,
    BarChart,
    CartesianGrid,
    Line,
    LineChart,
    ResponsiveContainer,
    Tooltip,
    XAxis,
    YAxis,
} from "recharts"

import api, { getApiErrorMessage } from "@/lib/api"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Label } from "@/components/ui/label"
import { toast } from "sonner"
import type {
    DeviceHealthResponse,
    DeviceListResponse,
    DeviceStatusResponse,
    TelemetryResponse,
} from "@/types/api"

type DeviceOption = {
    device_id: string
    name: string
}

function extractNumericMetrics(points: TelemetryResponse["points"]) {
    const metricNames = new Set<string>()
    const rows = points
        .slice()
        .reverse()
        .map((point) => {
            const base: Record<string, number | string> = {
                timestamp: point.timestamp,
            }

            if (point.data && typeof point.data === "object" && !Array.isArray(point.data)) {
                for (const [key, value] of Object.entries(point.data)) {
                    if (typeof value === "number" && Number.isFinite(value)) {
                        base[key] = value
                        metricNames.add(key)
                    }
                }
            }

            return base
        })

    return {
        rows,
        metricNames: Array.from(metricNames),
    }
}

export default function TelemetryPage() {
    const [devices, setDevices] = useState<DeviceOption[]>([])
    const [selectedDeviceId, setSelectedDeviceId] = useState("")
    const [telemetry, setTelemetry] = useState<TelemetryResponse | null>(null)
    const [deviceStatus, setDeviceStatus] = useState<DeviceStatusResponse | null>(null)
    const [deviceHealth, setDeviceHealth] = useState<DeviceHealthResponse | null>(null)
    const [selectedMetric, setSelectedMetric] = useState("")
    const [isLoading, setIsLoading] = useState(true)

    useEffect(() => {
        const loadDevices = async () => {
            try {
                const response = await api.get<DeviceListResponse>("/api/v1/devices")
                const nextDevices = response.data.devices.map((device) => ({
                    device_id: device.device_id,
                    name: device.name,
                }))
                setDevices(nextDevices)
                if (nextDevices[0]) {
                    setSelectedDeviceId(nextDevices[0].device_id)
                } else {
                    setIsLoading(false)
                }
            } catch (error) {
                toast.error(getApiErrorMessage(error, "Failed to load devices"))
                setIsLoading(false)
            }
        }

        loadDevices()
    }, [])

    const refreshTelemetry = async (deviceId: string) => {
        if (!deviceId) {
            setTelemetry(null)
            setDeviceStatus(null)
            setDeviceHealth(null)
            setSelectedMetric("")
            setIsLoading(false)
            return
        }

        setIsLoading(true)
        try {
            const [telemetryResponse, statusResponse, healthResponse] = await Promise.all([
                api.get<TelemetryResponse>(`/api/v1/devices/${deviceId}/telemetry?limit=50`),
                api.get<DeviceStatusResponse>(`/api/v1/devices/${deviceId}/status`),
                api.get<DeviceHealthResponse>(`/api/v1/devices/${deviceId}/health`),
            ])

            setTelemetry(telemetryResponse.data)
            setDeviceStatus(statusResponse.data)
            setDeviceHealth(healthResponse.data)

            const metrics = extractNumericMetrics(telemetryResponse.data.points).metricNames
            setSelectedMetric((current) => (current && metrics.includes(current) ? current : metrics[0] ?? ""))
        } catch (error) {
            setTelemetry(null)
            setDeviceStatus(null)
            setDeviceHealth(null)
            setSelectedMetric("")
            toast.error(getApiErrorMessage(error, "Failed to load telemetry"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        if (selectedDeviceId) {
            refreshTelemetry(selectedDeviceId)
        }
    }, [selectedDeviceId])

    const { rows, metricNames } = extractNumericMetrics(telemetry?.points ?? [])
    const latestPoint = telemetry?.points[0]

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

    if (isLoading && devices.length === 0) {
        return <div className="flex h-screen items-center justify-center">Loading telemetry...</div>
    }

    return (
        <motion.div
            initial="hidden"
            animate="show"
            variants={containerVariants}
            className="p-8 space-y-8 bg-background/50 min-h-full"
        >
            <motion.div variants={itemVariants} className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4 mb-8">
                <div>
                    <h2 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">System Telemetry</h2>
                    <p className="text-muted-foreground mt-2">Live device telemetry backed by `/api/v1/devices/:id/telemetry`.</p>
                </div>
                <Button variant="outline" onClick={() => refreshTelemetry(selectedDeviceId)} disabled={!selectedDeviceId || isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-4 md:grid-cols-4 mb-6">
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Device</CardDescription>
                        <CardTitle>{selectedDeviceId || "-"}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Status</CardDescription>
                        <CardTitle>{deviceStatus?.status ?? "-"}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Health</CardDescription>
                        <CardTitle>{deviceHealth?.health ?? "-"}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Points</CardDescription>
                        <CardTitle>{telemetry?.points.length ?? 0}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card className="mb-6">
                    <CardHeader>
                        <CardTitle>Selection</CardTitle>
                        <CardDescription>Choose a device and metric available in the telemetry payload.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4 md:grid-cols-2">
                        <div className="grid gap-2">
                            <Label htmlFor="telemetry-device" className="text-muted-foreground">Device</Label>
                            <select
                                id="telemetry-device"
                                className="bg-black/20 backdrop-blur-md rounded-xl h-11 border border-white/5 px-3 text-sm text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-primary"
                                value={selectedDeviceId}
                                onChange={(event) => setSelectedDeviceId(event.target.value)}
                            >
                                <option value="" className="bg-background">Select a device</option>
                                {devices.map((device) => (
                                    <option key={device.device_id} value={device.device_id} className="bg-background">
                                        {device.device_id} - {device.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="telemetry-metric" className="text-muted-foreground">Metric</Label>
                            <select
                                id="telemetry-metric"
                                className="bg-black/20 backdrop-blur-md rounded-xl h-11 border border-white/5 px-3 text-sm text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-primary"
                                value={selectedMetric}
                                onChange={(event) => setSelectedMetric(event.target.value)}
                            >
                                <option value="" className="bg-background">Select a metric</option>
                                {metricNames.map((metric) => (
                                    <option key={metric} value={metric} className="bg-background">
                                        {metric}
                                    </option>
                                ))}
                            </select>
                        </div>
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-4 md:grid-cols-2 lg:grid-cols-7">
                <Card className="col-span-4">
                    <CardHeader>
                        <CardTitle>Metric Timeline</CardTitle>
                        <CardDescription>
                            {selectedMetric ? `Latest series for ${selectedMetric}` : "No numeric telemetry metric available"}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="pl-2">
                        {selectedMetric ? (
                            <ResponsiveContainer width="100%" height={350}>
                                <LineChart data={rows}>
                                    <XAxis
                                        dataKey="timestamp"
                                        stroke="#888888"
                                        fontSize={12}
                                        tickLine={false}
                                        axisLine={false}
                                        tickFormatter={(value) => new Date(value).toLocaleTimeString()}
                                    />
                                    <YAxis stroke="#888888" fontSize={12} tickLine={false} axisLine={false} />
                                    <CartesianGrid strokeDasharray="3 3" className="stroke-muted" />
                                    <Tooltip
                                        labelFormatter={(value) => new Date(value).toLocaleString()}
                                        contentStyle={{ backgroundColor: "hsl(var(--card))", borderColor: "hsl(var(--border))" }}
                                        itemStyle={{ color: "hsl(var(--foreground))" }}
                                    />
                                    <Line type="monotone" dataKey={selectedMetric} stroke="#2563eb" strokeWidth={2} activeDot={{ r: 6 }} />
                                </LineChart>
                            </ResponsiveContainer>
                        ) : (
                            <div className="flex h-[350px] items-center justify-center text-sm text-muted-foreground">
                                This device does not expose top-level numeric telemetry fields yet.
                            </div>
                        )}
                    </CardContent>
                </Card>
                <Card className="col-span-3">
                    <CardHeader>
                        <CardTitle>Current Snapshot</CardTitle>
                        <CardDescription>Latest numeric values derived from the most recent telemetry point.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        {selectedMetric && rows.length > 0 ? (
                            <ResponsiveContainer width="100%" height={350}>
                                <BarChart
                                    data={metricNames.map((metric) => ({
                                        name: metric,
                                        value: Number(rows[rows.length - 1]?.[metric] ?? 0),
                                    }))}
                                >
                                    <XAxis dataKey="name" stroke="#888888" fontSize={12} tickLine={false} axisLine={false} />
                                    <YAxis stroke="#888888" fontSize={12} tickLine={false} axisLine={false} />
                                    <Tooltip contentStyle={{ backgroundColor: "hsl(var(--card))", borderColor: "hsl(var(--border))" }} />
                                    <Bar dataKey="value" fill="#16a34a" radius={[4, 4, 0, 0]} />
                                </BarChart>
                            </ResponsiveContainer>
                        ) : (
                            <div className="flex h-[350px] items-center justify-center text-sm text-muted-foreground">
                                No chartable values available.
                            </div>
                        )}
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card className="mt-6">
                    <CardHeader>
                        <CardTitle>Latest Raw Payload</CardTitle>
                        <CardDescription>
                            {latestPoint ? `Source: ${latestPoint.source} - ${new Date(latestPoint.timestamp).toLocaleString()}` : "No telemetry yet"}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <pre className="overflow-x-auto rounded-xl border-white/5 bg-black/20 backdrop-blur-md p-4 text-xs font-mono">
                            {latestPoint ? JSON.stringify(latestPoint.data, null, 2) : "No payload available."}
                        </pre>
                    </CardContent>
                </Card>
            </motion.div>
        </motion.div>
    )
}
