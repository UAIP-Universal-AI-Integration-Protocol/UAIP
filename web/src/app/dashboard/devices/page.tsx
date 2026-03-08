"use client"

import { useEffect, useState } from "react"
import { motion } from "framer-motion"
import { Loader2, RefreshCw, Send, Trash2 } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { parseJsonObject } from "@/lib/json"
import { DeviceInfo, DeviceCapabilitiesResponse, DeviceHealthResponse, DeviceStatusResponse, CommandResponse } from "@/types/api"
import { columns } from "./columns"
import { DataTable } from "@/components/ui/data-table"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"

export default function DevicesPage() {
    const [data, setData] = useState<DeviceInfo[]>([])
    const [selectedDeviceId, setSelectedDeviceId] = useState("")
    const [status, setStatus] = useState<DeviceStatusResponse | null>(null)
    const [health, setHealth] = useState<DeviceHealthResponse | null>(null)
    const [capabilities, setCapabilities] = useState<DeviceCapabilitiesResponse | null>(null)
    const [lastCommand, setLastCommand] = useState<CommandResponse | null>(null)
    const [isLoading, setIsLoading] = useState(true)
    const [isSubmitting, setIsSubmitting] = useState(false)

    const [commandAction, setCommandAction] = useState("ping")
    const [commandPayload, setCommandPayload] = useState('{\n  "origin": "dashboard"\n}')
    const [configPayload, setConfigPayload] = useState('{\n  "sampling_interval_seconds": 30\n}')

    const fetchDevices = async () => {
        setIsLoading(true)
        try {
            const response = await api.get<{ devices: DeviceInfo[]; total: number }>("/api/v1/devices")
            const devices = response.data.devices || []
            setData(devices)
            setSelectedDeviceId((current) => current || devices[0]?.device_id || "")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to load devices"), {
                description: "Could not connect to the device registry.",
            })
            setData([])
        } finally {
            setIsLoading(false)
        }
    }

    const fetchSelectedDeviceDetails = async (deviceId: string) => {
        if (!deviceId) {
            setStatus(null)
            setHealth(null)
            setCapabilities(null)
            return
        }

        try {
            const [statusResponse, healthResponse, capabilitiesResponse] = await Promise.all([
                api.get<DeviceStatusResponse>(`/api/v1/devices/${deviceId}/status`),
                api.get<DeviceHealthResponse>(`/api/v1/devices/${deviceId}/health`),
                api.get<DeviceCapabilitiesResponse>(`/api/v1/devices/${deviceId}/capabilities`),
            ])

            setStatus(statusResponse.data)
            setHealth(healthResponse.data)
            setCapabilities(capabilitiesResponse.data)
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to load device details"))
        }
    }

    useEffect(() => {
        fetchDevices()
    }, [])

    useEffect(() => {
        if (selectedDeviceId) {
            fetchSelectedDeviceDetails(selectedDeviceId)
        }
    }, [selectedDeviceId])

    const handleSendCommand = async () => {
        if (!selectedDeviceId) {
            return
        }

        setIsSubmitting(true)
        try {
            const response = await api.post<CommandResponse>(`/api/v1/devices/${selectedDeviceId}/command`, {
                action: commandAction,
                parameters: parseJsonObject(commandPayload, "Command payload"),
                priority: "normal",
            })
            setLastCommand(response.data)
            toast.success("Command queued")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to send command"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const handleUpdateConfig = async () => {
        if (!selectedDeviceId) {
            return
        }

        setIsSubmitting(true)
        try {
            await api.put(`/api/v1/devices/${selectedDeviceId}/config`, {
                configuration: parseJsonObject(configPayload, "Device configuration"),
            })
            toast.success("Configuration updated")
            await fetchDevices()
            await fetchSelectedDeviceDetails(selectedDeviceId)
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to update configuration"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const handleDelete = async () => {
        if (!selectedDeviceId) {
            return
        }

        setIsSubmitting(true)
        try {
            await api.delete(`/api/v1/devices/${selectedDeviceId}`)
            toast.success("Device deleted")
            setSelectedDeviceId("")
            await fetchDevices()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to delete device"))
        } finally {
            setIsSubmitting(false)
        }
    }

    return (
        <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5 }}
            className="p-8 space-y-8 bg-background/50 min-h-full"
        >
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h2 className="text-4xl font-extrabold tracking-tight text-gradient">Devices</h2>
                    <p className="text-muted-foreground mt-2">Manage the registry and trigger device operations exposed by the backend.</p>
                </div>
                <Button variant="outline" onClick={fetchDevices} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </div>

            {isLoading ? (
                <div className="flex h-[400px] items-center justify-center">
                    <Loader2 className="h-8 w-8 animate-spin text-muted-foreground" />
                </div>
            ) : (
                <>
                    <DataTable columns={columns} data={data} />

                    <motion.div
                        initial={{ opacity: 0, scale: 0.95 }}
                        animate={{ opacity: 1, scale: 1 }}
                        transition={{ duration: 0.5, delay: 0.2 }}
                        className="grid gap-6 xl:grid-cols-[1fr_1fr]"
                    >
                        <Card>
                            <CardHeader>
                                <CardTitle>Device Inspector</CardTitle>
                                <CardDescription>Read status, health and capabilities for a selected device.</CardDescription>
                            </CardHeader>
                            <CardContent className="grid gap-4">
                                <div className="grid gap-2">
                                    <Label htmlFor="device-select">Device</Label>
                                    <select
                                        id="device-select"
                                        className="border-input bg-black/20 backdrop-blur-md h-11 rounded-xl border px-3 text-sm focus:ring-2 focus:ring-primary focus:outline-none transition-all duration-300 w-full"
                                        value={selectedDeviceId}
                                        onChange={(event) => setSelectedDeviceId(event.target.value)}
                                    >
                                        <option value="">Select a device</option>
                                        {data.map((device) => (
                                            <option key={device.device_id} value={device.device_id}>
                                                {device.device_id} - {device.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div className="grid gap-4 md:grid-cols-3">
                                    <Card>
                                        <CardHeader className="pb-2">
                                            <CardDescription>Status</CardDescription>
                                            <CardTitle>{status?.status ?? "-"}</CardTitle>
                                        </CardHeader>
                                    </Card>
                                    <Card>
                                        <CardHeader className="pb-2">
                                            <CardDescription>Health</CardDescription>
                                            <CardTitle>{health?.health ?? "-"}</CardTitle>
                                        </CardHeader>
                                    </Card>
                                    <Card>
                                        <CardHeader className="pb-2">
                                            <CardDescription>Last Seen</CardDescription>
                                            <CardTitle className="text-base">{status?.last_seen ? new Date(status.last_seen).toLocaleString() : "-"}</CardTitle>
                                        </CardHeader>
                                    </Card>
                                </div>
                                {health ? (
                                    <div className="rounded-lg border p-4 text-sm text-muted-foreground">
                                        <div className="font-medium text-foreground mb-1">Health Message</div>
                                        <div>{health.message}</div>
                                    </div>
                                ) : null}
                                <div className="rounded-lg border p-4">
                                    <div className="flex items-center gap-2 mb-3">
                                        <span className="font-medium">Capabilities</span>
                                        {capabilities ? <Badge variant="secondary">{capabilities.device_id}</Badge> : null}
                                    </div>
                                    <pre className="overflow-x-auto text-xs text-muted-foreground">
                                        {capabilities ? JSON.stringify(capabilities.capabilities, null, 2) : "No capabilities loaded."}
                                    </pre>
                                </div>
                            </CardContent>
                        </Card>

                        <div className="grid gap-6">
                            <Card>
                                <CardHeader>
                                    <CardTitle>Send Command</CardTitle>
                                    <CardDescription>Queue a command through `/api/v1/devices/:id/command`.</CardDescription>
                                </CardHeader>
                                <CardContent className="grid gap-4">
                                    <Input
                                        placeholder="Action"
                                        value={commandAction}
                                        onChange={(event) => setCommandAction(event.target.value)}
                                    />
                                    <Textarea
                                        rows={6}
                                        value={commandPayload}
                                        onChange={(event) => setCommandPayload(event.target.value)}
                                    />
                                    <Button onClick={handleSendCommand} disabled={isSubmitting || !selectedDeviceId}>
                                        <Send className="mr-2 h-4 w-4" />
                                        Queue Command
                                    </Button>
                                    {lastCommand ? (
                                        <div className="rounded-lg border p-4 text-sm text-muted-foreground">
                                            <div className="font-medium text-foreground">{lastCommand.status}</div>
                                            <div>Message: {lastCommand.message_id}</div>
                                            <div>Queued: {new Date(lastCommand.queued_at).toLocaleString()}</div>
                                        </div>
                                    ) : null}
                                </CardContent>
                            </Card>

                            <Card>
                                <CardHeader>
                                    <CardTitle>Configuration</CardTitle>
                                    <CardDescription>Update the persisted device configuration payload.</CardDescription>
                                </CardHeader>
                                <CardContent className="grid gap-4">
                                    <Textarea
                                        rows={6}
                                        value={configPayload}
                                        onChange={(event) => setConfigPayload(event.target.value)}
                                    />
                                    <div className="flex gap-2">
                                        <Button variant="outline" onClick={handleUpdateConfig} disabled={isSubmitting || !selectedDeviceId}>
                                            Update Config
                                        </Button>
                                        <Button variant="outline" onClick={handleDelete} disabled={isSubmitting || !selectedDeviceId}>
                                            <Trash2 className="mr-2 h-4 w-4" />
                                            Delete Device
                                        </Button>
                                    </div>
                                </CardContent>
                            </Card>
                        </div>
                    </motion.div>
                </>
            )}
        </motion.div>
    )
}
