"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { motion, type Variants } from "framer-motion"
import {
    BrainCircuit,
    Cable,
    ListTree,
    PlugZap,
    RefreshCw,
    ShieldCheck,
    Sparkles,
    Workflow,
} from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"
import type {
    AgentListResponse,
    AgentSummary,
    CreateProviderConfigRequest,
    CreateSessionRequest,
    ProviderConfigListResponse,
    ProviderKind,
    ProviderTestResponse,
    SessionListResponse,
    SessionResponse,
    ToolCatalogResponse,
    ToolDescriptor,
} from "@/types/api"

function formatDate(value: string) {
    return new Date(value).toLocaleString()
}

const PROVIDER_KINDS: ProviderKind[] = [
    "mock",
    "openai_compatible",
    "anthropic",
    "ollama",
]

export default function IntelligencePage() {
    const [agents, setAgents] = useState<AgentSummary[]>([])
    const [sessions, setSessions] = useState<SessionResponse[]>([])
    const [providers, setProviders] = useState<ProviderConfigListResponse["providers"]>([])
    const [tools, setTools] = useState<ToolDescriptor[]>([])
    const [isLoading, setIsLoading] = useState(true)
    const [isCreatingProvider, setIsCreatingProvider] = useState(false)
    const [isCreatingSession, setIsCreatingSession] = useState(false)
    const [testingProviderId, setTestingProviderId] = useState<string | null>(null)

    const [selectedAgentId, setSelectedAgentId] = useState("")
    const [selectedProviderId, setSelectedProviderId] = useState("")
    const [sessionTitle, setSessionTitle] = useState("")

    const [providerName, setProviderName] = useState("")
    const [providerKind, setProviderKind] = useState<ProviderKind>("mock")
    const [providerModel, setProviderModel] = useState("uaip-mock")
    const [providerBaseUrl, setProviderBaseUrl] = useState("")
    const [providerApiKeyEnv, setProviderApiKeyEnv] = useState("")
    const [providerSystemPrompt, setProviderSystemPrompt] = useState("")

    const refreshData = async () => {
        setIsLoading(true)
        try {
            const [agentsResponse, sessionsResponse, providersResponse, toolsResponse] = await Promise.all([
                api.get<AgentListResponse>("/api/v1/ai/agents"),
                api.get<SessionListResponse>("/api/v1/ai/sessions"),
                api.get<ProviderConfigListResponse>("/api/v1/ai/providers"),
                api.get<ToolCatalogResponse>("/api/v1/ai/tools"),
            ])

            setAgents(agentsResponse.data.agents)
            setSessions(sessionsResponse.data.sessions)
            setProviders(providersResponse.data.providers)
            setTools(toolsResponse.data.tools)
        } catch (error) {
            setAgents([])
            setSessions([])
            setProviders([])
            setTools([])
            toast.error(getApiErrorMessage(error, "Failed to load intelligence workspace"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refreshData()
    }, [])

    useEffect(() => {
        if (!selectedAgentId && agents.length > 0) {
            setSelectedAgentId(agents[0].id)
        }
    }, [agents, selectedAgentId])

    const handleCreateProvider = async () => {
        if (!providerName.trim() || !providerModel.trim()) {
            toast.error("Provider name and model are required")
            return
        }

        setIsCreatingProvider(true)
        try {
            const payload: CreateProviderConfigRequest = {
                name: providerName.trim(),
                provider_kind: providerKind,
                model: providerModel.trim(),
                base_url: providerBaseUrl.trim() || undefined,
                api_key_env: providerApiKeyEnv.trim() || undefined,
                system_prompt: providerSystemPrompt.trim() || undefined,
                headers: {},
                config: {},
                enabled: true,
            }

            await api.post("/api/v1/ai/providers", payload)
            toast.success("Provider created")
            setProviderName("")
            setProviderBaseUrl("")
            setProviderApiKeyEnv("")
            setProviderSystemPrompt("")
            await refreshData()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create provider"))
        } finally {
            setIsCreatingProvider(false)
        }
    }

    const handleTestProvider = async (providerId: string) => {
        setTestingProviderId(providerId)
        try {
            const response = await api.post<ProviderTestResponse>(`/api/v1/ai/providers/${providerId}/test`)
            if (response.data.success) {
                toast.success(response.data.message || "Provider connection succeeded")
            } else {
                toast.error(response.data.message || "Provider connection failed")
            }
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to test provider"))
        } finally {
            setTestingProviderId(null)
        }
    }

    const handleCreateSession = async () => {
        if (!selectedAgentId) {
            toast.error("Select an agent first")
            return
        }

        setIsCreatingSession(true)
        try {
            const payload: CreateSessionRequest = {
                agent_id: selectedAgentId,
                provider_config_id: selectedProviderId || undefined,
                title: sessionTitle.trim() || undefined,
            }

            const response = await api.post<SessionResponse>("/api/v1/ai/sessions", payload)
            setSessions((current) => [response.data, ...current.filter((session) => session.session_id !== response.data.session_id)])
            setSessionTitle("")
            toast.success("AI session created")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create AI session"))
        } finally {
            setIsCreatingSession(false)
        }
    }

    const containerVariants: Variants = {
        hidden: { opacity: 0 },
        show: {
            opacity: 1,
            transition: { staggerChildren: 0.08 },
        },
    }

    const itemVariants: Variants = {
        hidden: { opacity: 0, y: 18 },
        show: { opacity: 1, y: 0, transition: { type: "spring", stiffness: 260, damping: 24 } },
    }

    return (
        <motion.div
            initial="hidden"
            animate="show"
            variants={containerVariants}
            className="min-h-full space-y-8 bg-background/50 p-8"
        >
            <motion.div variants={itemVariants} className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                <div>
                    <h2 className="text-4xl font-extrabold tracking-tight text-gradient">Intelligence</h2>
                    <p className="mt-2 text-muted-foreground">
                        Orchestrate agents, provider backends, internal tools and live sessions from the same control plane.
                    </p>
                </div>
                <Button variant="outline" onClick={refreshData} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Agents</CardDescription>
                        <CardTitle>{agents.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Providers</CardDescription>
                        <CardTitle>{providers.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Tools</CardDescription>
                        <CardTitle>{tools.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Live Sessions</CardDescription>
                        <CardTitle>{sessions.length}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[1.1fr_0.9fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Launch Session</CardTitle>
                        <CardDescription>
                            Bind an agent to an optional provider profile, then open the interactive runtime view.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-5">
                        <div className="grid gap-4 md:grid-cols-2">
                            <div className="grid gap-2">
                                <Label htmlFor="agent-id" className="text-muted-foreground">Agent</Label>
                                <select
                                    id="agent-id"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={selectedAgentId}
                                    onChange={(event) => setSelectedAgentId(event.target.value)}
                                >
                                    <option value="">Select an agent</option>
                                    {agents.map((agent) => (
                                        <option key={agent.id} value={agent.id}>
                                            {agent.name} ({agent.agent_type})
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="provider-id" className="text-muted-foreground">Provider Profile</Label>
                                <select
                                    id="provider-id"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={selectedProviderId}
                                    onChange={(event) => setSelectedProviderId(event.target.value)}
                                >
                                    <option value="">Agent default / automatic</option>
                                    {providers.map((provider) => (
                                        <option key={provider.id} value={provider.id}>
                                            {provider.name} ({provider.provider_kind})
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="session-title" className="text-muted-foreground">Title</Label>
                            <Input
                                id="session-title"
                                className="h-11 rounded-xl border-white/5 bg-black/20"
                                placeholder="Night shift diagnostics"
                                value={sessionTitle}
                                onChange={(event) => setSessionTitle(event.target.value)}
                            />
                        </div>
                        <Button onClick={handleCreateSession} disabled={isCreatingSession || agents.length === 0}>
                            <Sparkles className="mr-2 h-4 w-4" />
                            Create Session
                        </Button>
                        <div className="rounded-xl border border-white/5 bg-black/15 p-4 text-sm text-muted-foreground">
                            The runtime now supports session listing, chat completion, device attachment, termination and MCP access.
                        </div>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Create Provider</CardTitle>
                        <CardDescription>Register a tenant-scoped provider config for mock, cloud or local execution.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        <div className="grid gap-4 md:grid-cols-2">
                            <div className="grid gap-2">
                                <Label htmlFor="provider-name" className="text-muted-foreground">Name</Label>
                                <Input
                                    id="provider-name"
                                    className="h-11 rounded-xl border-white/5 bg-black/20"
                                    placeholder="OpenAI primary"
                                    value={providerName}
                                    onChange={(event) => setProviderName(event.target.value)}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="provider-kind" className="text-muted-foreground">Kind</Label>
                                <select
                                    id="provider-kind"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={providerKind}
                                    onChange={(event) => setProviderKind(event.target.value as ProviderKind)}
                                >
                                    {PROVIDER_KINDS.map((kind) => (
                                        <option key={kind} value={kind}>
                                            {kind}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>
                        <div className="grid gap-4 md:grid-cols-2">
                            <div className="grid gap-2">
                                <Label htmlFor="provider-model" className="text-muted-foreground">Model</Label>
                                <Input
                                    id="provider-model"
                                    className="h-11 rounded-xl border-white/5 bg-black/20"
                                    placeholder="gpt-4.1-mini"
                                    value={providerModel}
                                    onChange={(event) => setProviderModel(event.target.value)}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="provider-api-key-env" className="text-muted-foreground">API Key Env</Label>
                                <Input
                                    id="provider-api-key-env"
                                    className="h-11 rounded-xl border-white/5 bg-black/20"
                                    placeholder="OPENAI_API_KEY"
                                    value={providerApiKeyEnv}
                                    onChange={(event) => setProviderApiKeyEnv(event.target.value)}
                                />
                            </div>
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="provider-base-url" className="text-muted-foreground">Base URL</Label>
                            <Input
                                id="provider-base-url"
                                className="h-11 rounded-xl border-white/5 bg-black/20"
                                placeholder="https://api.openai.com"
                                value={providerBaseUrl}
                                onChange={(event) => setProviderBaseUrl(event.target.value)}
                            />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="provider-system-prompt" className="text-muted-foreground">System Prompt</Label>
                            <Textarea
                                id="provider-system-prompt"
                                className="min-h-28 rounded-xl border-white/5 bg-black/20"
                                placeholder="You are an operations copilot for industrial automation."
                                value={providerSystemPrompt}
                                onChange={(event) => setProviderSystemPrompt(event.target.value)}
                            />
                        </div>
                        <Button onClick={handleCreateProvider} disabled={isCreatingProvider}>
                            <PlugZap className="mr-2 h-4 w-4" />
                            Save Provider
                        </Button>
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[1.1fr_0.9fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Provider Catalog</CardTitle>
                        <CardDescription>Health-check each provider before routing live agent traffic through it.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {providers.length === 0 ? (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                No provider configs registered yet.
                            </div>
                        ) : (
                            providers.map((provider) => (
                                <div key={provider.id} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
                                        <div className="space-y-2">
                                            <div className="flex items-center gap-2">
                                                <Cable className="h-4 w-4" />
                                                <span className="font-medium">{provider.name}</span>
                                            </div>
                                            <div className="flex flex-wrap gap-2">
                                                <Badge variant="secondary">{provider.provider_kind}</Badge>
                                                <Badge variant="outline">{provider.model}</Badge>
                                                <Badge variant={provider.enabled ? "outline" : "secondary"}>
                                                    {provider.enabled ? "enabled" : "disabled"}
                                                </Badge>
                                            </div>
                                            <div className="text-xs text-muted-foreground break-all">{provider.id}</div>
                                            <div className="text-xs text-muted-foreground">
                                                Updated {formatDate(provider.updated_at)}
                                            </div>
                                        </div>
                                        <Button
                                            variant="outline"
                                            onClick={() => handleTestProvider(provider.id)}
                                            disabled={testingProviderId === provider.id}
                                        >
                                            <ShieldCheck className="mr-2 h-4 w-4" />
                                            Test
                                        </Button>
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Internal Tools</CardTitle>
                        <CardDescription>
                            These tools are available to the runtime and MCP surface for device and automation execution.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-3">
                        {tools.length === 0 ? (
                            <div className="text-sm text-muted-foreground">No tools reported by the backend.</div>
                        ) : (
                            tools.map((tool) => (
                                <div key={tool.name} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex items-center gap-2 text-sm font-medium">
                                        <ListTree className="h-4 w-4" />
                                        {tool.name}
                                    </div>
                                    <p className="mt-2 text-sm text-muted-foreground">{tool.description}</p>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[0.95fr_1.05fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Registered Agents</CardTitle>
                        <CardDescription>Tenant-scoped principals currently available to start sessions.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {agents.length === 0 ? (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                No AI agents available. Register one from the Agents page first.
                            </div>
                        ) : (
                            agents.map((agent) => (
                                <div key={agent.id} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
                                        <div className="space-y-2">
                                            <div className="flex items-center gap-2">
                                                <BrainCircuit className="h-4 w-4" />
                                                <span className="font-medium">{agent.name}</span>
                                            </div>
                                            <div className="flex flex-wrap gap-2">
                                                <Badge variant="secondary">{agent.agent_type}</Badge>
                                                <Badge variant="outline">{agent.provider}</Badge>
                                                <Badge variant={agent.active ? "outline" : "secondary"}>
                                                    {agent.active ? "active" : "inactive"}
                                                </Badge>
                                            </div>
                                            <div className="text-xs text-muted-foreground break-all">{agent.client_id}</div>
                                        </div>
                                        <Button
                                            variant="outline"
                                            onClick={() => {
                                                setSelectedAgentId(agent.id)
                                                toast.success(`Selected ${agent.name} for the next session`)
                                            }}
                                        >
                                            <Workflow className="mr-2 h-4 w-4" />
                                            Use
                                        </Button>
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Sessions</CardTitle>
                        <CardDescription>Live list from `/api/v1/ai/sessions` with direct access to the runtime view.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {sessions.length === 0 ? (
                            <div className="text-sm text-muted-foreground">No AI sessions created yet.</div>
                        ) : (
                            sessions.map((session) => (
                                <div key={session.session_id} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
                                        <div>
                                            <div className="font-medium break-all">{session.title || session.session_id}</div>
                                            <div className="text-xs text-muted-foreground break-all">Agent {session.agent_id}</div>
                                            <div className="mt-2 text-sm text-muted-foreground">
                                                Started {formatDate(session.started_at)} · Devices {session.devices.length}
                                            </div>
                                        </div>
                                        <div className="flex gap-2">
                                            <Badge>{session.state}</Badge>
                                            <Button variant="outline" asChild>
                                                <Link href={`/dashboard/intelligence/${session.session_id}`}>Open</Link>
                                            </Button>
                                        </div>
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </motion.div>
        </motion.div>
    )
}
