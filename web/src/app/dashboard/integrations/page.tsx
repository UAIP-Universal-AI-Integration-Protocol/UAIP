"use client"

import { useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { Database, Globe, Plug, Radio, RefreshCw, ShieldCheck } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"
import type { AdapterInfo, AdapterListResponse, AdapterTestResponse } from "@/types/api"

export default function IntegrationsPage() {
    const [adapters, setAdapters] = useState<AdapterInfo[]>([])
    const [isLoading, setIsLoading] = useState(true)
    const [testResult, setTestResult] = useState<AdapterTestResponse | null>(null)
    const [rawReadResult, setRawReadResult] = useState("")

    const [httpBaseUrl, setHttpBaseUrl] = useState("https://example.com")
    const [modbusAddress, setModbusAddress] = useState("127.0.0.1:502")
    const [modbusUnitId, setModbusUnitId] = useState("1")
    const [modbusRegisterAddress, setModbusRegisterAddress] = useState("0")
    const [modbusRegisterCount, setModbusRegisterCount] = useState("4")
    const [opcuaEndpoint, setOpcuaEndpoint] = useState("opc.tcp://localhost:4840")
    const [opcuaNodeId, setOpcuaNodeId] = useState("ns=2;s=Demo.Static.Scalar.Double")
    const [opcuaUsername, setOpcuaUsername] = useState("")
    const [opcuaPassword, setOpcuaPassword] = useState("")

    const refresh = async () => {
        setIsLoading(true)
        try {
            const response = await api.get<AdapterListResponse>("/api/v1/adapters")
            setAdapters(response.data.adapters)
        } catch (error) {
            setAdapters([])
            toast.error(getApiErrorMessage(error, "Failed to load adapters"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refresh()
    }, [])

    const runHttpTest = async () => {
        try {
            const response = await api.post<AdapterTestResponse>("/api/v1/adapters/http/test", {
                base_url: httpBaseUrl,
                timeout_seconds: 10,
                verify_tls: true,
            })
            setTestResult(response.data)
            toast.success("HTTP adapter test completed")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "HTTP adapter test failed"))
        }
    }

    const runModbusTest = async () => {
        try {
            const unitId = Number.parseInt(modbusUnitId, 10)
            const address = Number.parseInt(modbusRegisterAddress, 10)
            const count = Number.parseInt(modbusRegisterCount, 10)

            const response = await api.post<AdapterTestResponse>("/api/v1/adapters/modbus/test", {
                server_address: modbusAddress,
                unit_id: Number.isFinite(unitId) ? unitId : 1,
                connection_timeout: 10,
            })
            setTestResult(response.data)
            const readResponse = await api.post<{ values: number[] }>("/api/v1/adapters/modbus/read", {
                server_address: modbusAddress,
                unit_id: Number.isFinite(unitId) ? unitId : 1,
                address: Number.isFinite(address) ? address : 0,
                count: Number.isFinite(count) ? count : 4,
            })
            setRawReadResult(JSON.stringify(readResponse.data, null, 2))
            toast.success("Modbus adapter test completed")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Modbus adapter test failed"))
        }
    }

    const runOpcuaTest = async () => {
        try {
            const response = await api.post<AdapterTestResponse>("/api/v1/adapters/opcua/test", {
                endpoint_url: opcuaEndpoint,
                username: opcuaUsername || undefined,
                password: opcuaPassword || undefined,
            })
            setTestResult(response.data)
            const readResponse = await api.post("/api/v1/adapters/opcua/read", {
                endpoint_url: opcuaEndpoint,
                node_id: opcuaNodeId,
                username: opcuaUsername || undefined,
                password: opcuaPassword || undefined,
            })
            setRawReadResult(JSON.stringify(readResponse.data, null, 2))
            toast.success("OPC UA adapter test completed")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "OPC UA adapter test failed"))
        }
    }

    const runWebRtcOffer = async () => {
        try {
            const response = await api.post<{ sdp_type: string; sdp: string }>("/api/v1/adapters/webrtc/offer", {
                enable_audio: false,
                enable_video: false,
                enable_data_channels: true,
            })
            setTestResult({
                success: true,
                message: `WebRTC offer created (${response.data.sdp_type})`,
                details: response.data.sdp.slice(0, 160),
            })
            setRawReadResult(response.data.sdp)
            toast.success("WebRTC offer created")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "WebRTC offer failed"))
        }
    }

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
                    <h1 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">Integrations</h1>
                    <p className="text-muted-foreground mt-2">
                        Live adapter catalog and diagnostic tools wired to `/api/v1/adapters/*`.
                    </p>
                </div>
                <Button variant="outline" onClick={refresh} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid grid-cols-1 gap-6 md:grid-cols-2 xl:grid-cols-3">
                {adapters.map((adapter) => (
                    <Card key={adapter.adapter_type} className="h-full">
                        <CardHeader className="pb-4">
                            <div className="flex items-center justify-between gap-3">
                                <div className="p-3 rounded-2xl bg-primary/10 text-primary">
                                    <Plug className="w-5 h-5" />
                                </div>
                                <Badge variant="outline">{adapter.status}</Badge>
                            </div>
                            <CardTitle className="text-lg">{adapter.name}</CardTitle>
                            <CardDescription>{adapter.adapter_type}</CardDescription>
                        </CardHeader>
                        <CardContent className="space-y-4">
                            <p className="text-sm text-muted-foreground">{adapter.description}</p>
                            <div className="flex flex-wrap gap-2">
                                {adapter.supported_operations.map((operation) => (
                                    <Badge key={operation} variant="secondary">
                                        {operation}
                                    </Badge>
                                ))}
                            </div>
                        </CardContent>
                    </Card>
                ))}
            </motion.div>

            <motion.div variants={itemVariants}>
                <Tabs defaultValue="http" className="space-y-6">
                    <TabsList className="bg-black/20 backdrop-blur-md border border-white/5 rounded-xl p-1">
                        <TabsTrigger value="http">HTTP</TabsTrigger>
                        <TabsTrigger value="modbus">Modbus</TabsTrigger>
                        <TabsTrigger value="opcua">OPC UA</TabsTrigger>
                        <TabsTrigger value="webrtc">WebRTC</TabsTrigger>
                    </TabsList>

                    <TabsContent value="http">
                        <Card>
                            <CardHeader>
                                <CardTitle>HTTP Adapter Test</CardTitle>
                                <CardDescription>Runs the backend health check against a remote HTTP base URL.</CardDescription>
                            </CardHeader>
                            <CardContent className="grid gap-4">
                                <div className="grid gap-2">
                                    <Label htmlFor="http-base-url" className="text-muted-foreground">Base URL</Label>
                                    <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="http-base-url" value={httpBaseUrl} onChange={(event) => setHttpBaseUrl(event.target.value)} />
                                </div>
                                <Button onClick={runHttpTest}>
                                    <Globe className="mr-2 h-4 w-4" />
                                    Run HTTP Test
                                </Button>
                            </CardContent>
                        </Card>
                    </TabsContent>

                    <TabsContent value="modbus">
                        <Card>
                            <CardHeader>
                                <CardTitle>Modbus Diagnostics</CardTitle>
                                <CardDescription>Connection test plus a holding-register read sample.</CardDescription>
                            </CardHeader>
                            <CardContent className="grid gap-4">
                                <div className="grid gap-2">
                                    <Label htmlFor="modbus-address" className="text-muted-foreground">Server Address</Label>
                                    <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="modbus-address" value={modbusAddress} onChange={(event) => setModbusAddress(event.target.value)} />
                                </div>
                                <div className="grid gap-4 md:grid-cols-3">
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-unit" className="text-muted-foreground">Unit ID</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="modbus-unit" value={modbusUnitId} onChange={(event) => setModbusUnitId(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-register-address" className="text-muted-foreground">Register Address</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="modbus-register-address" value={modbusRegisterAddress} onChange={(event) => setModbusRegisterAddress(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-register-count" className="text-muted-foreground">Register Count</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="modbus-register-count" value={modbusRegisterCount} onChange={(event) => setModbusRegisterCount(event.target.value)} />
                                    </div>
                                </div>
                                <Button onClick={runModbusTest}>
                                    <Database className="mr-2 h-4 w-4" />
                                    Test Modbus
                                </Button>
                            </CardContent>
                        </Card>
                    </TabsContent>

                    <TabsContent value="opcua">
                        <Card>
                            <CardHeader>
                                <CardTitle>OPC UA Diagnostics</CardTitle>
                                <CardDescription>Backend connectivity check with an optional node read.</CardDescription>
                            </CardHeader>
                            <CardContent className="grid gap-4">
                                <div className="grid gap-2">
                                    <Label htmlFor="opcua-endpoint" className="text-muted-foreground">Endpoint URL</Label>
                                    <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="opcua-endpoint" value={opcuaEndpoint} onChange={(event) => setOpcuaEndpoint(event.target.value)} />
                                </div>
                                <div className="grid gap-2">
                                    <Label htmlFor="opcua-node" className="text-muted-foreground">Node ID</Label>
                                    <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="opcua-node" value={opcuaNodeId} onChange={(event) => setOpcuaNodeId(event.target.value)} />
                                </div>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="opcua-username" className="text-muted-foreground">Username</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="opcua-username" value={opcuaUsername} onChange={(event) => setOpcuaUsername(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="opcua-password" className="text-muted-foreground">Password</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="opcua-password" type="password" value={opcuaPassword} onChange={(event) => setOpcuaPassword(event.target.value)} />
                                    </div>
                                </div>
                                <Button onClick={runOpcuaTest}>
                                    <ShieldCheck className="mr-2 h-4 w-4" />
                                    Test OPC UA
                                </Button>
                            </CardContent>
                        </Card>
                    </TabsContent>

                    <TabsContent value="webrtc">
                        <Card>
                            <CardHeader>
                                <CardTitle>WebRTC Offer</CardTitle>
                                <CardDescription>Create an SDP offer via the backend adapter implementation.</CardDescription>
                            </CardHeader>
                            <CardContent className="grid gap-4">
                                <Button onClick={runWebRtcOffer}>
                                    <Radio className="mr-2 h-4 w-4" />
                                    Generate Offer
                                </Button>
                            </CardContent>
                        </Card>
                    </TabsContent>
                </Tabs>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Last Adapter Result</CardTitle>
                    </CardHeader>
                    <CardContent className="space-y-2 text-sm">
                        {testResult ? (
                            <>
                                <div className="font-medium">{testResult.message}</div>
                                <Badge variant={testResult.success ? "default" : "destructive"}>
                                    {testResult.success ? "success" : "failure"}
                                </Badge>
                                {testResult.details ? (
                                    <p className="text-muted-foreground break-all">{testResult.details}</p>
                                ) : null}
                            </>
                        ) : (
                            <div className="text-muted-foreground">No adapter test executed yet.</div>
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Raw Output</CardTitle>
                        <CardDescription>Payload returned by register, node or offer reads when available.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Textarea value={rawReadResult} readOnly rows={12} className="bg-black/20 backdrop-blur-md rounded-xl border-white/5 font-mono text-xs resize-none" />
                    </CardContent>
                </Card>
            </motion.div>
        </motion.div>
    )
}
