"use client"

import { useEffect, useMemo, useState } from "react"
import { motion } from "framer-motion"
import { Ban, CheckCircle2, Loader2, Pencil, Play, RefreshCw, Search, Trash2 } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { parseJsonObject } from "@/lib/json"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"
import type {
    ApprovalResult,
    ApproveDiscoveryCandidateRequest,
    CreateDiscoveryProfileRequest,
    DiscoveryCandidateListResponse,
    DiscoveryCandidateRecord,
    DiscoveryProfileListResponse,
    DiscoveryProfileRecord,
    DiscoveryProtocolListResponse,
    DiscoveryProtocolName,
    DiscoveryRunListResponse,
    DiscoveryRunRecord,
    DiscoveryScanDispatchResponse,
} from "@/types/api"

const ACTIVE_RUN_STATES = new Set(["queued", "running"])

function formatDate(value?: string | null) {
    if (!value) {
        return "-"
    }

    return new Date(value).toLocaleString()
}

function prettyJson(value: unknown) {
    return JSON.stringify(value, null, 2)
}

function splitValues(value: string) {
    return value
        .split(/\r?\n|,/)
        .map((item) => item.trim())
        .filter(Boolean)
}

function toInt(value: string, fallback: number) {
    const parsed = Number.parseInt(value, 10)
    return Number.isFinite(parsed) ? parsed : fallback
}

function confidenceClass(confidence: number) {
    if (confidence >= 0.85) {
        return "border-emerald-500/20 text-emerald-300"
    }
    if (confidence >= 0.65) {
        return "border-amber-500/20 text-amber-300"
    }

    return "border-slate-500/20 text-slate-300"
}

function asObject(value: unknown): Record<string, unknown> {
    return typeof value === "object" && value !== null && !Array.isArray(value)
        ? (value as Record<string, unknown>)
        : {}
}

function readString(value: unknown, fallback = "") {
    return typeof value === "string" ? value : fallback
}

function readNumber(value: unknown, fallback: number) {
    return typeof value === "number" && Number.isFinite(value) ? value : fallback
}

function readStringList(value: unknown) {
    return Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : []
}

function readScalarList(value: unknown) {
    if (!Array.isArray(value)) {
        return []
    }

    return value
        .map((item) => {
            if (typeof item === "string") {
                return item
            }
            if (typeof item === "number" && Number.isFinite(item)) {
                return String(item)
            }
            return null
        })
        .filter((item): item is string => Boolean(item))
}

export default function DiscoveryPage() {
    const [protocols, setProtocols] = useState<DiscoveryProtocolListResponse["protocols"]>([])
    const [profiles, setProfiles] = useState<DiscoveryProfileRecord[]>([])
    const [runs, setRuns] = useState<DiscoveryRunRecord[]>([])
    const [candidates, setCandidates] = useState<DiscoveryCandidateRecord[]>([])
    const [selectedRunId, setSelectedRunId] = useState("")
    const [isLoading, setIsLoading] = useState(true)
    const [isSavingProfile, setIsSavingProfile] = useState(false)
    const [isScanningProfileId, setIsScanningProfileId] = useState<string | null>(null)
    const [isApprovingCandidateId, setIsApprovingCandidateId] = useState<string | null>(null)
    const [isIgnoringCandidateId, setIsIgnoringCandidateId] = useState<string | null>(null)
    const [isDeletingProfileId, setIsDeletingProfileId] = useState<string | null>(null)
    const [editingProfileId, setEditingProfileId] = useState<string | null>(null)
    const [runProtocolFilter, setRunProtocolFilter] = useState<string>("all")
    const [runStateFilter, setRunStateFilter] = useState<string>("all")
    const [candidateApprovalFilter, setCandidateApprovalFilter] = useState<string>("all")
    const [candidateSearch, setCandidateSearch] = useState("")

    const [profileName, setProfileName] = useState("")
    const [profileProtocol, setProfileProtocol] = useState<DiscoveryProtocolName>("mqtt")
    const [profileEnabled, setProfileEnabled] = useState(true)

    const [mqttHost, setMqttHost] = useState("localhost")
    const [mqttPort, setMqttPort] = useState("1883")
    const [mqttUsername, setMqttUsername] = useState("")
    const [mqttPassword, setMqttPassword] = useState("")
    const [mqttClientId, setMqttClientId] = useState("")
    const [mqttTopicPatterns, setMqttTopicPatterns] = useState("devices/+/telemetry")
    const [mqttPayloadFormat, setMqttPayloadFormat] = useState("json")
    const [mqttListenTimeoutMs, setMqttListenTimeoutMs] = useState("5000")
    const [mqttIdentityDeviceId, setMqttIdentityDeviceId] = useState("device.id")
    const [mqttIdentityName, setMqttIdentityName] = useState("device.name")
    const [mqttIdentityManufacturer, setMqttIdentityManufacturer] = useState("device.manufacturer")
    const [mqttIdentityModel, setMqttIdentityModel] = useState("device.model")
    const [mqttIdentityType, setMqttIdentityType] = useState("device.type")
    const [mqttIdentityCapabilities, setMqttIdentityCapabilities] = useState("device.capabilities")

    const [modbusTargets, setModbusTargets] = useState("127.0.0.1")
    const [modbusPort, setModbusPort] = useState("502")
    const [modbusUnitIds, setModbusUnitIds] = useState("1")
    const [modbusProbeAddress, setModbusProbeAddress] = useState("0")
    const [modbusProbeCount, setModbusProbeCount] = useState("4")
    const [modbusProbeKind, setModbusProbeKind] = useState("holding")
    const [modbusTimeoutMs, setModbusTimeoutMs] = useState("1500")
    const [modbusRetries, setModbusRetries] = useState("1")
    const [modbusIdentityDeviceId, setModbusIdentityDeviceId] = useState("")
    const [modbusIdentityName, setModbusIdentityName] = useState("")
    const [modbusIdentityManufacturer, setModbusIdentityManufacturer] = useState("")
    const [modbusIdentityModel, setModbusIdentityModel] = useState("")
    const [modbusDeviceType, setModbusDeviceType] = useState("modbus")
    const [modbusCapabilities, setModbusCapabilities] = useState("telemetry")

    const [approvalDeviceId, setApprovalDeviceId] = useState("")
    const [approvalName, setApprovalName] = useState("")
    const [approvalType, setApprovalType] = useState("")
    const [approvalMetadata, setApprovalMetadata] = useState("{\n  \"owner\": \"operations\"\n}")
    const [approvalConfiguration, setApprovalConfiguration] = useState("{\n  \"sampling_interval_seconds\": 30\n}")

    const availableProtocols = useMemo(
        () => protocols.filter((protocol) => protocol.available).map((protocol) => protocol.protocol),
        [protocols],
    )

    const activeRuns = useMemo(
        () => runs.filter((run) => ACTIVE_RUN_STATES.has(run.state)).length,
        [runs],
    )

    const filteredRuns = useMemo(
        () =>
            runs.filter((run) => {
                if (runProtocolFilter !== "all" && run.protocol !== runProtocolFilter) {
                    return false
                }
                if (runStateFilter !== "all" && run.state !== runStateFilter) {
                    return false
                }
                return true
            }),
        [runProtocolFilter, runStateFilter, runs],
    )

    const filteredCandidates = useMemo(
        () =>
            candidates.filter((candidate) => {
                if (candidateApprovalFilter !== "all" && candidate.approval_state !== candidateApprovalFilter) {
                    return false
                }
                if (!candidateSearch.trim()) {
                    return true
                }

                const needle = candidateSearch.trim().toLowerCase()
                return (
                    candidate.display_name.toLowerCase().includes(needle) ||
                    candidate.dedupe_key.toLowerCase().includes(needle) ||
                    (candidate.device_id ?? "").toLowerCase().includes(needle)
                )
            }),
        [candidateApprovalFilter, candidateSearch, candidates],
    )

    const selectedRun = useMemo(
        () => runs.find((run) => run.id === selectedRunId) ?? null,
        [runs, selectedRunId],
    )

    const leadCandidate = candidates[0] ?? null

    const loadCandidatesForRun = async (runId: string) => {
        setSelectedRunId(runId)
        if (!runId) {
            setCandidates([])
            return
        }

        const response = await api.get<DiscoveryCandidateListResponse>(
            `/api/v1/discovery/runs/${runId}/candidates`,
        )
        setCandidates(response.data.candidates)
    }

    const loadDiscovery = async () => {
        setIsLoading(true)
        try {
            const [protocolsResponse, profilesResponse, runsResponse] = await Promise.all([
                api.get<DiscoveryProtocolListResponse>("/api/v1/discovery/protocols"),
                api.get<DiscoveryProfileListResponse>("/api/v1/discovery/profiles"),
                api.get<DiscoveryRunListResponse>("/api/v1/discovery/runs"),
            ])

            setProtocols(protocolsResponse.data.protocols)
            setProfiles(profilesResponse.data.profiles)
            setRuns(runsResponse.data.runs)

            const nextRunId = selectedRunId || runsResponse.data.runs[0]?.id || ""
            if (nextRunId) {
                await loadCandidatesForRun(nextRunId)
            } else {
                setCandidates([])
            }
        } catch (error) {
            setProtocols([])
            setProfiles([])
            setRuns([])
            setCandidates([])
            toast.error(getApiErrorMessage(error, "Failed to load discovery workspace"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        void loadDiscovery()
    }, [])

    useEffect(() => {
        if (availableProtocols.length > 0 && !availableProtocols.includes(profileProtocol)) {
            setProfileProtocol(availableProtocols[0])
        }
    }, [availableProtocols, profileProtocol])

    useEffect(() => {
        if (!activeRuns) {
            return
        }

        const timer = window.setInterval(() => {
            void loadDiscovery()
        }, 3000)

        return () => window.clearInterval(timer)
    }, [activeRuns, selectedRunId])

    const buildProfilePayload = (): CreateDiscoveryProfileRequest => {
        if (!profileName.trim()) {
            throw new Error("Profile name is required")
        }

        if (profileProtocol === "mqtt") {
            return {
                name: profileName.trim(),
                protocol: "mqtt",
                enabled: profileEnabled,
                config: {
                    host: mqttHost.trim(),
                    port: toInt(mqttPort, 1883),
                    username: mqttUsername.trim() || undefined,
                    password: mqttPassword.trim() || undefined,
                    client_id: mqttClientId.trim() || undefined,
                    topic_patterns: splitValues(mqttTopicPatterns),
                    payload_format: mqttPayloadFormat,
                    identity_mapping: {
                        device_id: mqttIdentityDeviceId.trim() || undefined,
                        name: mqttIdentityName.trim() || undefined,
                        manufacturer: mqttIdentityManufacturer.trim() || undefined,
                        model: mqttIdentityModel.trim() || undefined,
                        device_type: mqttIdentityType.trim() || undefined,
                        capabilities: mqttIdentityCapabilities.trim() || undefined,
                    },
                    listen_timeout_ms: toInt(mqttListenTimeoutMs, 5000),
                },
            }
        }

        const unitIds = splitValues(modbusUnitIds)
            .map((item) => Number.parseInt(item, 10))
            .filter((item) => Number.isFinite(item))

        const identityMapping: Record<string, unknown> = {
            device_type: modbusDeviceType.trim() || "modbus",
            capabilities: splitValues(modbusCapabilities),
        }

        if (modbusIdentityDeviceId.trim()) {
            identityMapping.device_id = {
                address: toInt(modbusIdentityDeviceId, 0),
                count: 4,
                kind: "holding",
                encoding: "ascii",
            }
        }
        if (modbusIdentityName.trim()) {
            identityMapping.name = {
                address: toInt(modbusIdentityName, 0),
                count: 8,
                kind: "holding",
                encoding: "ascii",
            }
        }
        if (modbusIdentityManufacturer.trim()) {
            identityMapping.manufacturer = {
                address: toInt(modbusIdentityManufacturer, 0),
                count: 8,
                kind: "holding",
                encoding: "ascii",
            }
        }
        if (modbusIdentityModel.trim()) {
            identityMapping.model = {
                address: toInt(modbusIdentityModel, 0),
                count: 8,
                kind: "holding",
                encoding: "ascii",
            }
        }

        return {
            name: profileName.trim(),
            protocol: "modbus",
            enabled: profileEnabled,
            config: {
                targets: splitValues(modbusTargets),
                port: toInt(modbusPort, 502),
                unit_ids: unitIds,
                probe_strategy: {
                    registers: [
                        {
                            address: toInt(modbusProbeAddress, 0),
                            count: toInt(modbusProbeCount, 4),
                            kind: modbusProbeKind,
                        },
                    ],
                    timeout_ms: toInt(modbusTimeoutMs, 1500),
                    max_retries: toInt(modbusRetries, 1),
                },
                identity_mapping: identityMapping,
            },
        }
    }

    const handleCreateProfile = async () => {
        setIsSavingProfile(true)
        try {
            const payload = buildProfilePayload()
            if (editingProfileId) {
                await api.put(`/api/v1/discovery/profiles/${editingProfileId}`, {
                    name: payload.name,
                    enabled: payload.enabled ?? true,
                    config: payload.config,
                })
                toast.success("Discovery profile updated")
            } else {
                await api.post("/api/v1/discovery/profiles", payload)
                toast.success("Discovery profile created")
            }
            clearProfileForm()
            await loadDiscovery()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to save discovery profile"))
        } finally {
            setIsSavingProfile(false)
        }
    }

    const handleRunScan = async (profileId: string) => {
        setIsScanningProfileId(profileId)
        try {
            const response = await api.post<DiscoveryScanDispatchResponse>(
                `/api/v1/discovery/profiles/${profileId}/scan`,
            )
            toast.success("Scan queued")
            await loadDiscovery()
            await loadCandidatesForRun(response.data.run.id)
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to start discovery scan"))
        } finally {
            setIsScanningProfileId(null)
        }
    }

    const buildApprovalPayload = (): ApproveDiscoveryCandidateRequest => ({
        device_id: approvalDeviceId.trim() || undefined,
        name: approvalName.trim() || undefined,
        device_type: approvalType.trim() || undefined,
        merge_metadata: parseJsonObject(approvalMetadata, "Approval metadata"),
        initial_configuration: parseJsonObject(approvalConfiguration, "Initial configuration"),
    })

    const handleApproveCandidate = async (candidateId: string) => {
        setIsApprovingCandidateId(candidateId)
        try {
            const response = await api.post<ApprovalResult>(
                `/api/v1/discovery/candidates/${candidateId}/approve`,
                buildApprovalPayload(),
            )
            toast.success(
                response.data.duplicate
                    ? `Candidate linked to existing device ${response.data.device.device_id}`
                    : `Device ${response.data.device.device_id} created`,
            )
            await loadDiscovery()
            if (selectedRunId) {
                await loadCandidatesForRun(selectedRunId)
            }
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to approve discovery candidate"))
        } finally {
            setIsApprovingCandidateId(null)
        }
    }

    const handleIgnoreCandidate = async (candidateId: string) => {
        setIsIgnoringCandidateId(candidateId)
        try {
            await api.post(`/api/v1/discovery/candidates/${candidateId}/ignore`)
            toast.success("Candidate ignored")
            await loadDiscovery()
            if (selectedRunId) {
                await loadCandidatesForRun(selectedRunId)
            }
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to ignore discovery candidate"))
        } finally {
            setIsIgnoringCandidateId(null)
        }
    }

    const clearProfileForm = () => {
        setEditingProfileId(null)
        setProfileName("")
        setProfileProtocol("mqtt")
        setProfileEnabled(true)
        setMqttHost("localhost")
        setMqttPort("1883")
        setMqttUsername("")
        setMqttPassword("")
        setMqttClientId("")
        setMqttTopicPatterns("devices/+/telemetry")
        setMqttPayloadFormat("json")
        setMqttListenTimeoutMs("5000")
        setMqttIdentityDeviceId("device.id")
        setMqttIdentityName("device.name")
        setMqttIdentityManufacturer("device.manufacturer")
        setMqttIdentityModel("device.model")
        setMqttIdentityType("device.type")
        setMqttIdentityCapabilities("device.capabilities")
        setModbusTargets("127.0.0.1")
        setModbusPort("502")
        setModbusUnitIds("1")
        setModbusProbeAddress("0")
        setModbusProbeCount("4")
        setModbusProbeKind("holding")
        setModbusTimeoutMs("1500")
        setModbusRetries("1")
        setModbusIdentityDeviceId("")
        setModbusIdentityName("")
        setModbusIdentityManufacturer("")
        setModbusIdentityModel("")
        setModbusDeviceType("modbus")
        setModbusCapabilities("telemetry")
    }

    const beginEditProfile = (profile: DiscoveryProfileRecord) => {
        const config = asObject(profile.config)
        setEditingProfileId(profile.id)
        setProfileName(profile.name)
        setProfileProtocol(profile.protocol)
        setProfileEnabled(profile.enabled)

        if (profile.protocol === "mqtt") {
            const mapping = asObject(config.identity_mapping)
            setMqttHost(readString(config.host, "localhost"))
            setMqttPort(String(readNumber(config.port, 1883)))
            setMqttUsername(readString(config.username))
            setMqttPassword(readString(config.password))
            setMqttClientId(readString(config.client_id))
            setMqttTopicPatterns(readStringList(config.topic_patterns).join("\n"))
            setMqttPayloadFormat(readString(config.payload_format, "json"))
            setMqttListenTimeoutMs(String(readNumber(config.listen_timeout_ms, 5000)))
            setMqttIdentityDeviceId(readString(mapping.device_id))
            setMqttIdentityName(readString(mapping.name))
            setMqttIdentityManufacturer(readString(mapping.manufacturer))
            setMqttIdentityModel(readString(mapping.model))
            setMqttIdentityType(readString(mapping.device_type))
            setMqttIdentityCapabilities(readString(mapping.capabilities))
            return
        }

        const strategy = asObject(config.probe_strategy)
        const firstRegister = Array.isArray(strategy.registers) ? asObject(strategy.registers[0]) : {}
        const mapping = asObject(config.identity_mapping)
        setModbusTargets(readScalarList(config.targets).join("\n"))
        setModbusPort(String(readNumber(config.port, 502)))
        setModbusUnitIds(readScalarList(config.unit_ids).join(","))
        setModbusProbeAddress(String(readNumber(firstRegister.address, 0)))
        setModbusProbeCount(String(readNumber(firstRegister.count, 4)))
        setModbusProbeKind(readString(firstRegister.kind, "holding"))
        setModbusTimeoutMs(String(readNumber(strategy.timeout_ms, 1500)))
        setModbusRetries(String(readNumber(strategy.max_retries, 1)))
        setModbusDeviceType(readString(mapping.device_type, "modbus"))
        setModbusCapabilities(readScalarList(mapping.capabilities).join(","))
        setModbusIdentityDeviceId(String(readNumber(asObject(mapping.device_id).address, 0)).replace(/^0$/, ""))
        setModbusIdentityName(String(readNumber(asObject(mapping.name).address, 0)).replace(/^0$/, ""))
        setModbusIdentityManufacturer(String(readNumber(asObject(mapping.manufacturer).address, 0)).replace(/^0$/, ""))
        setModbusIdentityModel(String(readNumber(asObject(mapping.model).address, 0)).replace(/^0$/, ""))
    }

    const handleDeleteProfile = async (profileId: string) => {
        setIsDeletingProfileId(profileId)
        try {
            await api.delete(`/api/v1/discovery/profiles/${profileId}`)
            if (editingProfileId === profileId) {
                clearProfileForm()
            }
            toast.success("Discovery profile deleted")
            await loadDiscovery()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to delete discovery profile"))
        } finally {
            setIsDeletingProfileId(null)
        }
    }

    return (
        <motion.div
            initial={{ opacity: 0, y: 18 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.4 }}
            className="min-h-full space-y-8 bg-background/50 p-8"
        >
            <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                <div>
                    <h2 className="text-4xl font-extrabold tracking-tight text-gradient">Discovery</h2>
                    <p className="mt-2 text-muted-foreground">
                        Launch MQTT and Modbus scans, review tenant-scoped candidates, then approve them into the device registry.
                    </p>
                </div>
                <Button variant="outline" onClick={() => void loadDiscovery()} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </div>

            <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Protocols</CardDescription>
                        <CardTitle>{protocols.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Profiles</CardDescription>
                        <CardTitle>{profiles.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Active Runs</CardDescription>
                        <CardTitle>{activeRuns}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Candidates</CardDescription>
                        <CardTitle>{candidates.length}</CardTitle>
                    </CardHeader>
                </Card>
            </div>

            <div className="grid gap-6 xl:grid-cols-[1.1fr_0.9fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>{editingProfileId ? "Edit Discovery Profile" : "Create Discovery Profile"}</CardTitle>
                        <CardDescription>
                            Configure the network profile the backend will use to scan on demand.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-5">
                        <div className="grid gap-4 md:grid-cols-3">
                            <div className="grid gap-2 md:col-span-2">
                                <Label htmlFor="profile-name">Profile Name</Label>
                                <Input
                                    id="profile-name"
                                    className="h-11 rounded-xl border-white/5 bg-black/20"
                                    placeholder="Factory MQTT retained topics"
                                    value={profileName}
                                    onChange={(event) => setProfileName(event.target.value)}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="profile-protocol">Protocol</Label>
                                <select
                                    id="profile-protocol"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={profileProtocol}
                                    disabled={Boolean(editingProfileId)}
                                    onChange={(event) => setProfileProtocol(event.target.value as DiscoveryProtocolName)}
                                >
                                    {availableProtocols.map((protocol) => (
                                        <option key={protocol} value={protocol}>
                                            {protocol}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>

                        <label className="flex items-center gap-3 rounded-xl border border-white/5 bg-black/10 px-4 py-3 text-sm">
                            <input
                                type="checkbox"
                                className="h-4 w-4"
                                checked={profileEnabled}
                                onChange={(event) => setProfileEnabled(event.target.checked)}
                            />
                            Enable this profile immediately after creation
                        </label>

                        {profileProtocol === "mqtt" ? (
                            <div className="grid gap-4">
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-host">Broker Host</Label>
                                        <Input id="mqtt-host" value={mqttHost} onChange={(event) => setMqttHost(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-port">Broker Port</Label>
                                        <Input id="mqtt-port" value={mqttPort} onChange={(event) => setMqttPort(event.target.value)} />
                                    </div>
                                </div>
                                <div className="grid gap-4 md:grid-cols-3">
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-username">Username</Label>
                                        <Input id="mqtt-username" value={mqttUsername} onChange={(event) => setMqttUsername(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-password">Password</Label>
                                        <Input id="mqtt-password" type="password" value={mqttPassword} onChange={(event) => setMqttPassword(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-client-id">Client ID</Label>
                                        <Input id="mqtt-client-id" value={mqttClientId} onChange={(event) => setMqttClientId(event.target.value)} />
                                    </div>
                                </div>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-topics">Topic Patterns</Label>
                                        <Textarea
                                            id="mqtt-topics"
                                            className="min-h-28 rounded-xl border-white/5 bg-black/20"
                                            value={mqttTopicPatterns}
                                            onChange={(event) => setMqttTopicPatterns(event.target.value)}
                                        />
                                    </div>
                                    <div className="grid gap-4">
                                        <div className="grid gap-2">
                                            <Label htmlFor="mqtt-payload-format">Payload Format</Label>
                                            <select
                                                id="mqtt-payload-format"
                                                className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                                value={mqttPayloadFormat}
                                                onChange={(event) => setMqttPayloadFormat(event.target.value)}
                                            >
                                                <option value="json">json</option>
                                                <option value="raw">raw</option>
                                            </select>
                                        </div>
                                        <div className="grid gap-2">
                                            <Label htmlFor="mqtt-timeout">Listen Timeout (ms)</Label>
                                            <Input id="mqtt-timeout" value={mqttListenTimeoutMs} onChange={(event) => setMqttListenTimeoutMs(event.target.value)} />
                                        </div>
                                    </div>
                                </div>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-device-id-path">Device ID Path</Label>
                                        <Input id="mqtt-device-id-path" value={mqttIdentityDeviceId} onChange={(event) => setMqttIdentityDeviceId(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-name-path">Name Path</Label>
                                        <Input id="mqtt-name-path" value={mqttIdentityName} onChange={(event) => setMqttIdentityName(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-manufacturer-path">Manufacturer Path</Label>
                                        <Input id="mqtt-manufacturer-path" value={mqttIdentityManufacturer} onChange={(event) => setMqttIdentityManufacturer(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-model-path">Model Path</Label>
                                        <Input id="mqtt-model-path" value={mqttIdentityModel} onChange={(event) => setMqttIdentityModel(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-type-path">Device Type Path</Label>
                                        <Input id="mqtt-type-path" value={mqttIdentityType} onChange={(event) => setMqttIdentityType(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="mqtt-capabilities-path">Capabilities Path</Label>
                                        <Input id="mqtt-capabilities-path" value={mqttIdentityCapabilities} onChange={(event) => setMqttIdentityCapabilities(event.target.value)} />
                                    </div>
                                </div>
                            </div>
                        ) : (
                            <div className="grid gap-4">
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-targets">Targets / CIDR</Label>
                                        <Textarea
                                            id="modbus-targets"
                                            className="min-h-28 rounded-xl border-white/5 bg-black/20"
                                            value={modbusTargets}
                                            onChange={(event) => setModbusTargets(event.target.value)}
                                        />
                                    </div>
                                    <div className="grid gap-4">
                                        <div className="grid gap-2">
                                            <Label htmlFor="modbus-port">TCP Port</Label>
                                            <Input id="modbus-port" value={modbusPort} onChange={(event) => setModbusPort(event.target.value)} />
                                        </div>
                                        <div className="grid gap-2">
                                            <Label htmlFor="modbus-unit-ids">Unit IDs</Label>
                                            <Input id="modbus-unit-ids" value={modbusUnitIds} onChange={(event) => setModbusUnitIds(event.target.value)} />
                                        </div>
                                        <div className="grid gap-2">
                                            <Label htmlFor="modbus-device-type">Device Type</Label>
                                            <Input id="modbus-device-type" value={modbusDeviceType} onChange={(event) => setModbusDeviceType(event.target.value)} />
                                        </div>
                                    </div>
                                </div>
                                <div className="grid gap-4 md:grid-cols-4">
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-probe-address">Probe Address</Label>
                                        <Input id="modbus-probe-address" value={modbusProbeAddress} onChange={(event) => setModbusProbeAddress(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-probe-count">Probe Count</Label>
                                        <Input id="modbus-probe-count" value={modbusProbeCount} onChange={(event) => setModbusProbeCount(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-probe-kind">Probe Kind</Label>
                                        <select
                                            id="modbus-probe-kind"
                                            className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                            value={modbusProbeKind}
                                            onChange={(event) => setModbusProbeKind(event.target.value)}
                                        >
                                            <option value="holding">holding</option>
                                            <option value="input">input</option>
                                        </select>
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-timeout">Timeout (ms)</Label>
                                        <Input id="modbus-timeout" value={modbusTimeoutMs} onChange={(event) => setModbusTimeoutMs(event.target.value)} />
                                    </div>
                                </div>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-retries">Retries</Label>
                                        <Input id="modbus-retries" value={modbusRetries} onChange={(event) => setModbusRetries(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-capabilities">Capabilities</Label>
                                        <Input id="modbus-capabilities" value={modbusCapabilities} onChange={(event) => setModbusCapabilities(event.target.value)} />
                                    </div>
                                </div>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-device-id-register">Device ID Register</Label>
                                        <Input id="modbus-device-id-register" value={modbusIdentityDeviceId} onChange={(event) => setModbusIdentityDeviceId(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-name-register">Name Register</Label>
                                        <Input id="modbus-name-register" value={modbusIdentityName} onChange={(event) => setModbusIdentityName(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-manufacturer-register">Manufacturer Register</Label>
                                        <Input id="modbus-manufacturer-register" value={modbusIdentityManufacturer} onChange={(event) => setModbusIdentityManufacturer(event.target.value)} />
                                    </div>
                                    <div className="grid gap-2">
                                        <Label htmlFor="modbus-model-register">Model Register</Label>
                                        <Input id="modbus-model-register" value={modbusIdentityModel} onChange={(event) => setModbusIdentityModel(event.target.value)} />
                                    </div>
                                </div>
                            </div>
                        )}

                        <div className="flex flex-wrap gap-3">
                            <Button onClick={handleCreateProfile} disabled={isSavingProfile}>
                                {isSavingProfile ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <Search className="mr-2 h-4 w-4" />}
                                {editingProfileId ? "Update Profile" : "Save Profile"}
                            </Button>
                            {editingProfileId ? (
                                <Button variant="outline" onClick={clearProfileForm} disabled={isSavingProfile}>
                                    Cancel Edit
                                </Button>
                            ) : null}
                        </div>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Protocol Coverage</CardTitle>
                        <CardDescription>Current discovery surface exposed by the backend runtime.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-3">
                        {protocols.map((protocol) => (
                            <div key={protocol.protocol} className="rounded-xl border border-white/5 p-4">
                                <div className="flex items-center justify-between gap-3">
                                    <div className="font-medium">{protocol.protocol}</div>
                                    <div className="flex gap-2">
                                        <Badge variant={protocol.available ? "outline" : "secondary"}>
                                            {protocol.available ? "available" : "planned"}
                                        </Badge>
                                        <Badge variant="secondary">{protocol.maturity}</Badge>
                                    </div>
                                </div>
                                <p className="mt-2 text-sm text-muted-foreground">{protocol.description}</p>
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>

            <div className="grid gap-6 xl:grid-cols-[1fr_1fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Profiles</CardTitle>
                        <CardDescription>Run scans manually and inspect the serialized profile config sent to the backend.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {isLoading ? (
                            <div className="flex h-48 items-center justify-center">
                                <Loader2 className="h-8 w-8 animate-spin text-muted-foreground" />
                            </div>
                        ) : profiles.length === 0 ? (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                No discovery profiles created yet.
                            </div>
                        ) : (
                            profiles.map((profile) => (
                                <div key={profile.id} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
                                        <div className="space-y-2">
                                            <div className="font-medium">{profile.name}</div>
                                            <div className="flex flex-wrap gap-2">
                                                <Badge variant="secondary">{profile.protocol}</Badge>
                                                <Badge variant={profile.enabled ? "outline" : "secondary"}>
                                                    {profile.enabled ? "enabled" : "disabled"}
                                                </Badge>
                                            </div>
                                            <div className="text-xs text-muted-foreground">
                                                Updated {formatDate(profile.updated_at)} · Last run {formatDate(profile.last_run_at)}
                                            </div>
                                        </div>
                                        <Button
                                            variant="outline"
                                            onClick={() => void handleRunScan(profile.id)}
                                            disabled={isScanningProfileId === profile.id || !profile.enabled}
                                        >
                                            {isScanningProfileId === profile.id ? (
                                                <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                                            ) : (
                                                <Play className="mr-2 h-4 w-4" />
                                            )}
                                            Run Scan
                                        </Button>
                                        <Button variant="outline" onClick={() => beginEditProfile(profile)}>
                                            <Pencil className="mr-2 h-4 w-4" />
                                            Edit
                                        </Button>
                                        <Button
                                            variant="outline"
                                            onClick={() => void handleDeleteProfile(profile.id)}
                                            disabled={isDeletingProfileId === profile.id}
                                        >
                                            {isDeletingProfileId === profile.id ? (
                                                <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                                            ) : (
                                                <Trash2 className="mr-2 h-4 w-4" />
                                            )}
                                            Delete
                                        </Button>
                                    </div>
                                    <pre className="mt-4 overflow-x-auto rounded-lg bg-black/20 p-3 text-xs text-muted-foreground">
                                        {prettyJson(profile.config)}
                                    </pre>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Runs</CardTitle>
                        <CardDescription>Poll active scans and open the candidates for the selected run.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        <div className="grid gap-4 md:grid-cols-2">
                            <div className="grid gap-2">
                                <Label htmlFor="run-protocol-filter">Protocol Filter</Label>
                                <select
                                    id="run-protocol-filter"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={runProtocolFilter}
                                    onChange={(event) => setRunProtocolFilter(event.target.value)}
                                >
                                    <option value="all">all</option>
                                    {availableProtocols.map((protocol) => (
                                        <option key={protocol} value={protocol}>
                                            {protocol}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="run-state-filter">State Filter</Label>
                                <select
                                    id="run-state-filter"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={runStateFilter}
                                    onChange={(event) => setRunStateFilter(event.target.value)}
                                >
                                    <option value="all">all</option>
                                    <option value="queued">queued</option>
                                    <option value="running">running</option>
                                    <option value="completed">completed</option>
                                    <option value="failed">failed</option>
                                    <option value="cancelled">cancelled</option>
                                </select>
                            </div>
                        </div>
                        {filteredRuns.length === 0 ? (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                No runs match the current filters.
                            </div>
                        ) : (
                            filteredRuns.map((run) => (
                                <button
                                    key={run.id}
                                    type="button"
                                    className={`rounded-xl border p-4 text-left transition ${
                                        selectedRunId === run.id ? "border-primary bg-primary/5" : "border-white/5 bg-black/10 hover:bg-black/20"
                                    }`}
                                    onClick={() => void loadCandidatesForRun(run.id)}
                                >
                                    <div className="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
                                        <div className="space-y-2">
                                            <div className="font-medium break-all">{run.id}</div>
                                            <div className="flex flex-wrap gap-2">
                                                <Badge variant="secondary">{run.protocol}</Badge>
                                                <Badge variant={run.state === "completed" ? "outline" : "secondary"}>{run.state}</Badge>
                                            </div>
                                            <div className="text-xs text-muted-foreground">
                                                Requested by {run.requested_by} · Created {formatDate(run.created_at)}
                                            </div>
                                        </div>
                                        <div className="text-xs text-muted-foreground">
                                            {run.error ? `Error: ${run.error}` : `Completed ${formatDate(run.completed_at)}`}
                                        </div>
                                    </div>
                                </button>
                            ))
                        )}
                    </CardContent>
                </Card>
            </div>

            <div className="grid gap-6 xl:grid-cols-[1.05fr_0.95fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Run Candidates</CardTitle>
                        <CardDescription>
                            {selectedRun
                                ? `Candidates discovered by run ${selectedRun.id}.`
                                : "Select a run to inspect its candidates."}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        <div className="grid gap-4 md:grid-cols-[0.7fr_1.3fr]">
                            <div className="grid gap-2">
                                <Label htmlFor="candidate-approval-filter">Approval Filter</Label>
                                <select
                                    id="candidate-approval-filter"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={candidateApprovalFilter}
                                    onChange={(event) => setCandidateApprovalFilter(event.target.value)}
                                >
                                    <option value="all">all</option>
                                    <option value="new">new</option>
                                    <option value="ignored">ignored</option>
                                    <option value="registered">registered</option>
                                    <option value="duplicate">duplicate</option>
                                    <option value="error">error</option>
                                </select>
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="candidate-search">Search</Label>
                                <Input
                                    id="candidate-search"
                                    value={candidateSearch}
                                    onChange={(event) => setCandidateSearch(event.target.value)}
                                    placeholder="Search by name, dedupe key or device id"
                                />
                            </div>
                        </div>
                        {!selectedRunId ? (
                            <div className="text-sm text-muted-foreground">No run selected yet.</div>
                        ) : filteredCandidates.length === 0 ? (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                No candidates match the current filters.
                            </div>
                        ) : (
                            filteredCandidates.map((candidate) => (
                                <div key={candidate.id} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
                                        <div className="space-y-2">
                                            <div className="font-medium">{candidate.display_name}</div>
                                            <div className="flex flex-wrap gap-2">
                                                <Badge variant="secondary">{candidate.protocol}</Badge>
                                                <Badge variant="outline">{candidate.approval_state}</Badge>
                                                <Badge variant="outline" className={confidenceClass(candidate.confidence)}>
                                                    confidence {candidate.confidence.toFixed(2)}
                                                </Badge>
                                            </div>
                                            <div className="text-xs text-muted-foreground break-all">{candidate.dedupe_key}</div>
                                            {candidate.device_id ? (
                                                <div className="text-xs text-muted-foreground">Registered as {candidate.device_id}</div>
                                            ) : null}
                                        </div>
                                        <div className="flex flex-wrap gap-2">
                                            <Button
                                                variant="outline"
                                                onClick={() => void handleApproveCandidate(candidate.id)}
                                                disabled={
                                                    isApprovingCandidateId === candidate.id ||
                                                    candidate.approval_state === "registered" ||
                                                    candidate.approval_state === "duplicate"
                                                }
                                            >
                                                {isApprovingCandidateId === candidate.id ? (
                                                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                                                ) : (
                                                    <CheckCircle2 className="mr-2 h-4 w-4" />
                                                )}
                                                Approve
                                            </Button>
                                            <Button
                                                variant="outline"
                                                onClick={() => void handleIgnoreCandidate(candidate.id)}
                                                disabled={isIgnoringCandidateId === candidate.id || candidate.approval_state === "ignored"}
                                            >
                                                {isIgnoringCandidateId === candidate.id ? (
                                                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                                                ) : (
                                                    <Ban className="mr-2 h-4 w-4" />
                                                )}
                                                Ignore
                                            </Button>
                                        </div>
                                    </div>
                                    <div className="mt-4 grid gap-4 xl:grid-cols-2">
                                        <pre className="overflow-x-auto rounded-lg bg-black/20 p-3 text-xs text-muted-foreground">
                                            {prettyJson(candidate.identity)}
                                        </pre>
                                        <pre className="overflow-x-auto rounded-lg bg-black/20 p-3 text-xs text-muted-foreground">
                                            {prettyJson(candidate.endpoint)}
                                        </pre>
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Approval Overrides</CardTitle>
                        <CardDescription>Optional payload merged when a candidate becomes a registered device.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        <div className="grid gap-4 md:grid-cols-2">
                            <div className="grid gap-2">
                                <Label htmlFor="approval-device-id">Device ID Override</Label>
                                <Input id="approval-device-id" value={approvalDeviceId} onChange={(event) => setApprovalDeviceId(event.target.value)} />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="approval-name">Name Override</Label>
                                <Input id="approval-name" value={approvalName} onChange={(event) => setApprovalName(event.target.value)} />
                            </div>
                            <div className="grid gap-2 md:col-span-2">
                                <Label htmlFor="approval-type">Device Type Override</Label>
                                <Input id="approval-type" value={approvalType} onChange={(event) => setApprovalType(event.target.value)} />
                            </div>
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="approval-metadata">Metadata Merge</Label>
                            <Textarea
                                id="approval-metadata"
                                className="min-h-32 rounded-xl border-white/5 bg-black/20"
                                value={approvalMetadata}
                                onChange={(event) => setApprovalMetadata(event.target.value)}
                            />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="approval-config">Initial Configuration</Label>
                            <Textarea
                                id="approval-config"
                                className="min-h-32 rounded-xl border-white/5 bg-black/20"
                                value={approvalConfiguration}
                                onChange={(event) => setApprovalConfiguration(event.target.value)}
                            />
                        </div>
                        <div className="rounded-xl border border-white/5 bg-black/10 p-4 text-sm text-muted-foreground">
                            {leadCandidate ? (
                                <>
                                    The approval payload is ready for candidate{" "}
                                    <span className="font-medium text-foreground">{leadCandidate.display_name}</span>.
                                </>
                            ) : (
                                <>Launch a run and pick a candidate to onboard it into the registry.</>
                            )}
                        </div>
                    </CardContent>
                </Card>
            </div>
        </motion.div>
    )
}
