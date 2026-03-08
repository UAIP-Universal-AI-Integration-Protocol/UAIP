"use client"

import { useEffect, useState } from "react"
import { ArrowLeft, Bot, Cpu, Paperclip, RefreshCw, Send, SquareTerminal, Wrench } from "lucide-react"
import { useParams, useRouter } from "next/navigation"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"
import type {
    AddDeviceRequest,
    ChatCompletionRequest,
    ChatCompletionResponse,
    ProviderConfigListResponse,
    SessionMessageListResponse,
    SessionMessageRecord,
    SessionResponse,
    SuccessResponse,
} from "@/types/api"

function formatDate(value: string) {
    return new Date(value).toLocaleString()
}

function formatJson(value: unknown) {
    return JSON.stringify(value, null, 2)
}

export default function AgentSessionPage() {
    const params = useParams()
    const router = useRouter()
    const sessionId = params.id as string

    const [session, setSession] = useState<SessionResponse | null>(null)
    const [messages, setMessages] = useState<SessionMessageRecord[]>([])
    const [providers, setProviders] = useState<ProviderConfigListResponse["providers"]>([])
    const [isLoading, setIsLoading] = useState(true)
    const [isSending, setIsSending] = useState(false)
    const [isAttaching, setIsAttaching] = useState(false)
    const [isTerminating, setIsTerminating] = useState(false)
    const [lastCompletion, setLastCompletion] = useState<ChatCompletionResponse | null>(null)

    const [content, setContent] = useState("")
    const [systemPrompt, setSystemPrompt] = useState("")
    const [deviceId, setDeviceId] = useState("")
    const [selectedProviderId, setSelectedProviderId] = useState("")
    const [toolsEnabled, setToolsEnabled] = useState(true)

    const refresh = async () => {
        setIsLoading(true)
        try {
            const [sessionResponse, messageResponse, providerResponse] = await Promise.all([
                api.get<SessionResponse>(`/api/v1/ai/sessions/${sessionId}`),
                api.get<SessionMessageListResponse>(`/api/v1/ai/sessions/${sessionId}/messages`),
                api.get<ProviderConfigListResponse>("/api/v1/ai/providers"),
            ])

            setSession(sessionResponse.data)
            setMessages(messageResponse.data.messages)
            setProviders(providerResponse.data.providers)
            setSelectedProviderId((current) => current || sessionResponse.data.provider_config_id || "")
        } catch (error) {
            setSession(null)
            setMessages([])
            toast.error(getApiErrorMessage(error, "Failed to load AI session"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refresh()
    }, [sessionId])

    const handleSend = async () => {
        if (!content.trim()) {
            toast.error("Message content is required")
            return
        }

        setIsSending(true)
        try {
            const payload: ChatCompletionRequest = {
                content: content.trim(),
                provider_config_id: selectedProviderId || undefined,
                system_prompt: systemPrompt.trim() || undefined,
                enable_tools: toolsEnabled,
            }

            const response = await api.post<ChatCompletionResponse>(`/api/v1/ai/sessions/${sessionId}/messages`, payload)
            setLastCompletion(response.data)
            setContent("")
            toast.success("Interaction completed")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to send interaction"))
        } finally {
            setIsSending(false)
        }
    }

    const handleAttachDevice = async () => {
        if (!deviceId.trim()) {
            toast.error("Device ID is required")
            return
        }

        setIsAttaching(true)
        try {
            const payload: AddDeviceRequest = { device_id: deviceId.trim() }
            const response = await api.post<SuccessResponse>(`/api/v1/ai/sessions/${sessionId}/devices`, payload)
            toast.success(response.data.message || "Device attached")
            setDeviceId("")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to attach device"))
        } finally {
            setIsAttaching(false)
        }
    }

    const handleTerminate = async () => {
        setIsTerminating(true)
        try {
            const response = await api.post<SuccessResponse>(`/api/v1/ai/sessions/${sessionId}/terminate`)
            toast.success(response.data.message || "Session terminated")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to terminate session"))
        } finally {
            setIsTerminating(false)
        }
    }

    return (
        <div className="container mx-auto space-y-8 px-8 py-10">
            <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                <div className="flex items-center gap-3">
                    <Button variant="ghost" size="icon" onClick={() => router.back()}>
                        <ArrowLeft className="h-5 w-5" />
                    </Button>
                    <div>
                        <h2 className="text-3xl font-bold tracking-tight">AI Session</h2>
                        <p className="text-muted-foreground">
                            Live runtime view with persisted chat history, provider override, tool execution and device attachment.
                        </p>
                    </div>
                </div>
                <div className="flex gap-2">
                    <Button variant="outline" onClick={refresh} disabled={isLoading}>
                        <RefreshCw className="mr-2 h-4 w-4" />
                        Refresh
                    </Button>
                    <Button variant="destructive" onClick={handleTerminate} disabled={isTerminating || session?.state === "terminated"}>
                        <SquareTerminal className="mr-2 h-4 w-4" />
                        Terminate
                    </Button>
                </div>
            </div>

            <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Session</CardDescription>
                        <CardTitle className="break-all text-base">{session?.title || session?.session_id || sessionId}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Agent</CardDescription>
                        <CardTitle className="break-all text-base">{session?.agent_id ?? "-"}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>State</CardDescription>
                        <CardTitle>{session?.state ?? "-"}</CardTitle>
                    </CardHeader>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Attached Devices</CardDescription>
                        <CardTitle>{session?.devices.length ?? 0}</CardTitle>
                    </CardHeader>
                </Card>
            </div>

            <div className="grid gap-6 xl:grid-cols-[1.05fr_0.95fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Conversation</CardTitle>
                        <CardDescription>Messages are persisted in `/api/v1/ai/sessions/:session_id/messages`.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {messages.length === 0 ? (
                            <div className="rounded-xl border border-dashed border-white/10 p-6 text-sm text-muted-foreground">
                                No messages yet. Send the first prompt to start this run.
                            </div>
                        ) : (
                            messages.map((message) => (
                                <div key={message.id} className="rounded-xl border border-white/5 p-4">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Badge variant="secondary">{message.role}</Badge>
                                        {message.tool_name ? <Badge variant="outline">{message.tool_name}</Badge> : null}
                                        <span className="text-xs text-muted-foreground">{formatDate(message.created_at)}</span>
                                    </div>
                                    <div className="mt-3 whitespace-pre-wrap text-sm">{message.content}</div>
                                    {message.tool_calls ? (
                                        <pre className="mt-3 overflow-x-auto rounded-lg border bg-muted/30 p-3 text-xs">
                                            {formatJson(message.tool_calls)}
                                        </pre>
                                    ) : null}
                                    {message.tool_results ? (
                                        <pre className="mt-3 overflow-x-auto rounded-lg border bg-muted/30 p-3 text-xs">
                                            {formatJson(message.tool_results)}
                                        </pre>
                                    ) : null}
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <div className="grid gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle>Send Interaction</CardTitle>
                            <CardDescription>Route a prompt through the selected provider profile and optional tools.</CardDescription>
                        </CardHeader>
                        <CardContent className="grid gap-4">
                            <div className="grid gap-2">
                                <Label htmlFor="provider-id" className="text-muted-foreground">Provider Override</Label>
                                <select
                                    id="provider-id"
                                    className="border-input h-11 rounded-xl border border-white/5 bg-black/20 px-3 text-sm"
                                    value={selectedProviderId}
                                    onChange={(event) => setSelectedProviderId(event.target.value)}
                                >
                                    <option value="">Use session default</option>
                                    {providers.map((provider) => (
                                        <option key={provider.id} value={provider.id}>
                                            {provider.name} ({provider.provider_kind})
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="system-prompt" className="text-muted-foreground">System Prompt</Label>
                                <Textarea
                                    id="system-prompt"
                                    className="min-h-24 rounded-xl border-white/5 bg-black/20"
                                    placeholder="Prioritize safe device actions and explain each automation step."
                                    value={systemPrompt}
                                    onChange={(event) => setSystemPrompt(event.target.value)}
                                />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="content" className="text-muted-foreground">Prompt</Label>
                                <Textarea
                                    id="content"
                                    className="min-h-32 rounded-xl border-white/5 bg-black/20"
                                    placeholder="Inspect the session devices, summarize the latest telemetry and recommend the next workflow."
                                    value={content}
                                    onChange={(event) => setContent(event.target.value)}
                                />
                            </div>
                            <label className="flex items-center gap-3 text-sm text-muted-foreground">
                                <input
                                    type="checkbox"
                                    checked={toolsEnabled}
                                    onChange={(event) => setToolsEnabled(event.target.checked)}
                                />
                                Enable internal tools and automation actions
                            </label>
                            <Button onClick={handleSend} disabled={isSending || session?.state === "terminated"}>
                                <Send className="mr-2 h-4 w-4" />
                                Send
                            </Button>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Attach Device</CardTitle>
                            <CardDescription>Bind a device to the session so tools and agent runs can target it.</CardDescription>
                        </CardHeader>
                        <CardContent className="grid gap-4">
                            <div className="grid gap-2">
                                <Label htmlFor="device-id" className="text-muted-foreground">Device ID</Label>
                                <Input
                                    id="device-id"
                                    className="h-11 rounded-xl border-white/5 bg-black/20"
                                    placeholder="device-001"
                                    value={deviceId}
                                    onChange={(event) => setDeviceId(event.target.value)}
                                />
                            </div>
                            <Button onClick={handleAttachDevice} disabled={isAttaching || session?.state === "terminated"}>
                                <Paperclip className="mr-2 h-4 w-4" />
                                Attach Device
                            </Button>
                            <div className="flex flex-wrap gap-2">
                                {(session?.devices ?? []).map((attachedDeviceId) => (
                                    <Badge key={attachedDeviceId} variant="secondary">
                                        {attachedDeviceId}
                                    </Badge>
                                ))}
                            </div>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Runtime Metadata</CardTitle>
                            <CardDescription>Most recent completion metadata returned by the backend.</CardDescription>
                        </CardHeader>
                        <CardContent className="grid gap-4">
                            {lastCompletion ? (
                                <>
                                    <div className="grid gap-3 text-sm">
                                        <div className="flex items-center gap-2">
                                            <Bot className="h-4 w-4" />
                                            <span>{lastCompletion.model}</span>
                                        </div>
                                        <div className="flex items-center gap-2">
                                            <Cpu className="h-4 w-4" />
                                            <span>{lastCompletion.provider_kind}</span>
                                        </div>
                                        <div className="flex items-center gap-2">
                                            <Wrench className="h-4 w-4" />
                                            <span>{lastCompletion.tool_results.length} tool calls</span>
                                        </div>
                                    </div>
                                    <div className="rounded-xl border border-white/5 bg-black/15 p-4 text-sm">
                                        {lastCompletion.reply}
                                    </div>
                                    {lastCompletion.tool_results.length > 0 ? (
                                        <pre className="overflow-x-auto rounded-lg border bg-muted/30 p-3 text-xs">
                                            {formatJson(lastCompletion.tool_results)}
                                        </pre>
                                    ) : null}
                                </>
                            ) : (
                                <div className="text-sm text-muted-foreground">
                                    No completion metadata captured yet for this page session.
                                </div>
                            )}
                        </CardContent>
                    </Card>
                </div>
            </div>
        </div>
    )
}
