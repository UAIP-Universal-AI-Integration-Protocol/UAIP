"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { motion, type Variants } from "framer-motion"
import { Bot, BrainCircuit, KeyRound, Plus, RefreshCw, Workflow } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { toast } from "sonner"
import type {
    AgentListResponse,
    AgentResponse,
    AgentSummary,
    AgentType,
    SessionListResponse,
    SessionResponse,
} from "@/types/api"

function formatDate(value: string) {
    return new Date(value).toLocaleString()
}

const AGENT_TYPES: AgentType[] = [
    "conversational",
    "automation",
    "monitoring",
    "control",
    "diagnostic",
    "predictive",
    "multi_purpose",
    "custom",
]

export default function AgentsPage() {
    const [agents, setAgents] = useState<AgentSummary[]>([])
    const [sessions, setSessions] = useState<SessionResponse[]>([])
    const [latestAgent, setLatestAgent] = useState<AgentResponse | null>(null)
    const [isLoading, setIsLoading] = useState(true)
    const [isSubmitting, setIsSubmitting] = useState(false)

    const [name, setName] = useState("")
    const [agentType, setAgentType] = useState<AgentType>("automation")
    const [version, setVersion] = useState("1.0.0")
    const [provider, setProvider] = useState("custom")

    const refreshData = async () => {
        setIsLoading(true)
        try {
            const [agentsResponse, sessionsResponse] = await Promise.all([
                api.get<AgentListResponse>("/api/v1/ai/agents"),
                api.get<SessionListResponse>("/api/v1/ai/sessions"),
            ])
            setAgents(agentsResponse.data.agents)
            setSessions(sessionsResponse.data.sessions)
        } catch (error) {
            setAgents([])
            setSessions([])
            toast.error(getApiErrorMessage(error, "Failed to load AI agents"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refreshData()
    }, [])

    const handleRegister = async () => {
        setIsSubmitting(true)
        try {
            const response = await api.post<AgentResponse>("/api/v1/ai/agents/register", {
                name,
                agent_type: agentType,
                version,
                provider,
            })
            setLatestAgent(response.data)
            setName("")
            toast.success("Agent registered")
            await refreshData()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to register agent"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const handleCreateSession = async (agentId: string) => {
        try {
            await api.post<SessionResponse>("/api/v1/ai/sessions", {
                agent_id: agentId,
                title: `Session ${new Date().toLocaleTimeString()}`,
            })
            toast.success("Session created")
            await refreshData()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create session"))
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
        hidden: { opacity: 0, y: 20 },
        show: { opacity: 1, y: 0, transition: { type: "spring", stiffness: 260, damping: 24 } },
    }

    return (
        <motion.div
            initial="hidden"
            animate="show"
            variants={containerVariants}
            className="p-8 space-y-8 bg-background/50 min-h-full"
        >
            <motion.div variants={itemVariants} className="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                <div>
                    <h1 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">AI Agents</h1>
                    <p className="text-muted-foreground mt-2">
                        Provision agent identities, inspect scopes, and launch sessions backed by the tenant-aware AI runtime.
                    </p>
                </div>
                <Button variant="outline" onClick={refreshData} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 md:grid-cols-4">
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Registered Agents</CardDescription>
                        <CardTitle>{agents.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Active Sessions</CardDescription>
                        <CardTitle>{sessions.filter((session) => session.state === "active").length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Unique Providers</CardDescription>
                        <CardTitle>{new Set(agents.map((agent) => agent.provider)).size}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Scope Count</CardDescription>
                        <CardTitle>{agents.reduce((count, agent) => count + agent.scopes.length, 0)}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[1.05fr_0.95fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Register Agent</CardTitle>
                        <CardDescription>Create a real AI principal with credentials and default scopes.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-5">
                        <div className="grid gap-2">
                            <Label htmlFor="agent-name" className="text-muted-foreground">Name</Label>
                            <Input
                                id="agent-name"
                                className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                placeholder="Factory orchestrator"
                                value={name}
                                onChange={(event) => setName(event.target.value)}
                            />
                        </div>
                        <div className="grid gap-4 md:grid-cols-3">
                            <div className="grid gap-2">
                                <Label htmlFor="agent-type" className="text-muted-foreground">Type</Label>
                                <select
                                    id="agent-type"
                                    className="border-input bg-black/20 backdrop-blur-md h-11 rounded-xl border-white/5 px-3 text-sm focus:ring-2 focus:ring-primary focus:outline-none transition-all duration-300 w-full"
                                    value={agentType}
                                    onChange={(event) => setAgentType(event.target.value as AgentType)}
                                >
                                    {AGENT_TYPES.map((value) => (
                                        <option key={value} value={value}>
                                            {value}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="agent-version" className="text-muted-foreground">Version</Label>
                                <Input
                                    id="agent-version"
                                    className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                    value={version}
                                    onChange={(event) => setVersion(event.target.value)}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="agent-provider" className="text-muted-foreground">Provider Label</Label>
                                <Input
                                    id="agent-provider"
                                    className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                    value={provider}
                                    onChange={(event) => setProvider(event.target.value)}
                                />
                            </div>
                        </div>
                        <Button onClick={handleRegister} disabled={isSubmitting || !name.trim()}>
                            <Plus className="mr-2 h-4 w-4" />
                            Register Agent
                        </Button>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Latest Credentials</CardTitle>
                        <CardDescription>Client credentials are only returned at creation time. Persist them in your secret manager.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {latestAgent ? (
                            <>
                                <div className="rounded-xl border border-white/5 bg-black/15 p-4">
                                    <div className="flex items-center gap-2 text-sm font-medium">
                                        <KeyRound className="h-4 w-4" />
                                        {latestAgent.name}
                                    </div>
                                    <div className="mt-3 space-y-2 text-sm">
                                        <div>
                                            <div className="text-muted-foreground">Client ID</div>
                                            <div className="font-mono break-all">{latestAgent.client_id}</div>
                                        </div>
                                        <div>
                                            <div className="text-muted-foreground">Client Secret</div>
                                            <div className="font-mono break-all">{latestAgent.client_secret}</div>
                                        </div>
                                    </div>
                                </div>
                                <div className="flex flex-wrap gap-2">
                                    {latestAgent.scopes.map((scope) => (
                                        <Badge key={scope} variant="secondary">{scope}</Badge>
                                    ))}
                                </div>
                            </>
                        ) : (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                Register an agent to display its generated credentials here.
                            </div>
                        )}
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 md:grid-cols-2 xl:grid-cols-3">
                {agents.map((agent) => (
                    <Card key={agent.id} className="relative overflow-hidden">
                        <div className="absolute inset-x-0 top-0 h-1 bg-primary/70" />
                        <CardHeader className="pb-4">
                            <div className="flex justify-between items-start gap-4">
                                <div className="p-3 rounded-xl bg-primary/10 text-primary">
                                    <BrainCircuit className="w-5 h-5" />
                                </div>
                                <Badge variant={agent.active ? "outline" : "secondary"}>
                                    {agent.active ? "active" : "inactive"}
                                </Badge>
                            </div>
                            <CardTitle className="text-lg font-bold mt-4 text-foreground">{agent.name}</CardTitle>
                            <p className="font-mono text-xs text-muted-foreground break-all">{agent.client_id}</p>
                        </CardHeader>
                        <CardContent className="grid gap-4">
                            <div className="grid gap-2 text-sm">
                                <div className="flex items-center justify-between gap-3">
                                    <span className="text-muted-foreground">Type</span>
                                    <span className="font-medium">{agent.agent_type}</span>
                                </div>
                                <div className="flex items-center justify-between gap-3">
                                    <span className="text-muted-foreground">Provider</span>
                                    <span className="font-medium">{agent.provider}</span>
                                </div>
                                <div className="flex items-center justify-between gap-3">
                                    <span className="text-muted-foreground">Version</span>
                                    <span className="font-medium">{agent.version}</span>
                                </div>
                                <div className="flex items-center justify-between gap-3">
                                    <span className="text-muted-foreground">Registered</span>
                                    <span className="font-medium">{formatDate(agent.registered_at)}</span>
                                </div>
                            </div>
                            <div className="flex flex-wrap gap-2">
                                {agent.scopes.length === 0 ? (
                                    <Badge variant="secondary">No scopes</Badge>
                                ) : (
                                    agent.scopes.map((scope) => (
                                        <Badge key={scope} variant="secondary">
                                            {scope}
                                        </Badge>
                                    ))
                                )}
                            </div>
                            <div className="flex gap-3">
                                <Button onClick={() => handleCreateSession(agent.id)} className="flex-1">
                                    <Workflow className="mr-2 h-4 w-4" />
                                    Start Session
                                </Button>
                                <Button variant="outline" asChild>
                                    <Link href="/dashboard/intelligence">Providers</Link>
                                </Button>
                            </div>
                        </CardContent>
                    </Card>
                ))}
                {!isLoading && agents.length === 0 ? (
                    <Card className="border-dashed">
                        <CardContent className="flex min-h-56 flex-col items-center justify-center gap-3 text-center text-muted-foreground">
                            <Bot className="h-8 w-8" />
                            <p>No AI agents are currently registered.</p>
                        </CardContent>
                    </Card>
                ) : null}
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card>
                    <CardHeader>
                        <CardTitle>Recent Sessions</CardTitle>
                        <CardDescription>Live list from `/api/v1/ai/sessions`.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {sessions.length === 0 ? (
                            <div className="text-sm text-muted-foreground">No sessions created yet.</div>
                        ) : (
                            sessions.map((session) => (
                                <div key={session.session_id} className="rounded-lg border p-4">
                                    <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
                                        <div>
                                            <div className="font-medium break-all">{session.title || session.session_id}</div>
                                            <div className="text-xs text-muted-foreground break-all">Agent {session.agent_id}</div>
                                            <div className="mt-2 text-sm text-muted-foreground">
                                                Started: {formatDate(session.started_at)} - Devices: {session.devices.length}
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
