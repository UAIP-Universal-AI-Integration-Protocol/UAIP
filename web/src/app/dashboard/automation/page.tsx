"use client"

import { useCallback, useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { useRouter } from "next/navigation"
import {
    Activity,
    GitBranch,
    Play,
    Plus,
    RefreshCw,
    Settings,
    ShieldCheck,
    Trash2,
    Workflow as WorkflowIcon,
    Zap,
} from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle, CardFooter } from "@/components/ui/card"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { toast } from "sonner"
import type {
    Rule,
    RuleListResponse,
    Scenario,
    ScenarioListResponse,
    Workflow,
    WorkflowListResponse,
    WorkflowExecutionResponse,
    WorkflowExecutionListResponse,
} from "@/types/api"

function formatDate(value?: string | null) {
    if (!value) return "Never"
    return new Date(value).toLocaleDateString(undefined, {
        month: "short",
        day: "numeric",
        year: "numeric"
    })
}

export default function AutomationHubPage() {
    const router = useRouter()

    const [scenarios, setScenarios] = useState<Scenario[]>([])
    const [rules, setRules] = useState<Rule[]>([])
    const [workflows, setWorkflows] = useState<Workflow[]>([])
    const [executions, setExecutions] = useState<WorkflowExecutionResponse[]>([])
    const [isLoading, setIsLoading] = useState(true)

    const refreshAll = useCallback(async () => {
        setIsLoading(true)
        try {
            const [scenarioRes, ruleRes, workflowRes, execRes] = await Promise.allSettled([
                api.get<ScenarioListResponse>("/api/v1/scenarios"),
                api.get<RuleListResponse>("/api/v1/automation/rules"),
                api.get<WorkflowListResponse>("/api/v1/automation/workflows"),
                api.get<WorkflowExecutionListResponse>("/api/v1/automation/workflows/executions"),
            ])

            if (scenarioRes.status === "fulfilled") setScenarios(scenarioRes.value.data.scenarios)
            if (ruleRes.status === "fulfilled") setRules(ruleRes.value.data.rules)
            if (workflowRes.status === "fulfilled") setWorkflows(workflowRes.value.data.workflows)
            if (execRes.status === "fulfilled") setExecutions(execRes.value.data.executions)
        } catch (error) {
            console.error("Failed to fetch automation hub data", error)
        } finally {
            setIsLoading(false)
        }
    }, [])

    useEffect(() => {
        refreshAll()
    }, [refreshAll])

    const handleCreateNew = async (type: "scenario" | "workflow") => {
        try {
            if (type === "scenario") {
                const res = await api.post<Scenario>("/api/v1/scenarios", {
                    name: "New Scenario",
                    description: "A new automation scenario",
                    enabled: false,
                    actions: [],
                })
                toast.success("Scenario created")
                router.push(`/dashboard/automation/${res.data.id}?type=scenario`)
            } else {
                const res = await api.post<Workflow>("/api/v1/automation/workflows", {
                    name: "New Workflow",
                    enabled: false,
                    steps: [],
                })
                toast.success("Workflow created")
                router.push(`/dashboard/automation/${res.data.id}?type=workflow`)
            }
        } catch (error) {
            toast.error(getApiErrorMessage(error, `Failed to create ${type}`))
        }
    }

    const handleDelete = async (id: string, type: "scenario" | "workflow" | "rule") => {
        try {
            const endpoint =
                type === "scenario" ? `/api/v1/scenarios/${id}` :
                    type === "workflow" ? `/api/v1/automation/workflows/${id}` :
                        `/api/v1/automation/rules/${id}`

            await api.delete(endpoint)
            toast.success(`${type} deleted successfully`)
            await refreshAll()
        } catch (error) {
            toast.error(getApiErrorMessage(error, `Failed to delete ${type}`))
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
            <motion.div variants={itemVariants} className="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                <div>
                    <h1 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">Automation Hub</h1>
                    <p className="text-muted-foreground">
                        Manage all your automation programs, scenarios, and workflows in one place.
                    </p>
                </div>
                <div className="flex gap-3">
                    <Button variant="outline" onClick={refreshAll} disabled={isLoading} className="rounded-xl border-white/10 bg-black/20 backdrop-blur-md">
                        <RefreshCw className="mr-2 h-4 w-4" />
                        Refresh
                    </Button>
                </div>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 md:grid-cols-4">
                <Card className="bg-black/20 backdrop-blur-md border-white/5 rounded-2xl">
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center gap-2"><Zap className="w-4 h-4 text-emerald-500" /> Scenarios</CardDescription>
                        <CardTitle className="text-3xl">{scenarios.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="bg-black/20 backdrop-blur-md border-white/5 rounded-2xl">
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center gap-2"><WorkflowIcon className="w-4 h-4 text-blue-500" /> Workflows</CardDescription>
                        <CardTitle className="text-3xl">{workflows.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="bg-black/20 backdrop-blur-md border-white/5 rounded-2xl">
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center gap-2"><ShieldCheck className="w-4 h-4 text-purple-500" /> Rules</CardDescription>
                        <CardTitle className="text-3xl">{rules.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="bg-black/20 backdrop-blur-md border-white/5 rounded-2xl">
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center gap-2"><Activity className="w-4 h-4 text-amber-500" /> Executions</CardDescription>
                        <CardTitle className="text-3xl">{executions.length}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Tabs defaultValue="scenarios" className="space-y-6">
                    <TabsList className="bg-black/20 backdrop-blur-md border border-white/5 rounded-xl p-1">
                        <TabsTrigger value="scenarios" className="rounded-lg">Scenarios</TabsTrigger>
                        <TabsTrigger value="workflows" className="rounded-lg">Workflows</TabsTrigger>
                        <TabsTrigger value="rules" className="rounded-lg">Rules</TabsTrigger>
                        <TabsTrigger value="executions" className="rounded-lg">Logs & Executions</TabsTrigger>
                    </TabsList>

                    <TabsContent value="scenarios" className="space-y-6">
                        <div className="flex justify-between items-center">
                            <h3 className="text-xl font-semibold tracking-tight">Your Scenarios</h3>
                            <Button onClick={() => handleCreateNew("scenario")} className="rounded-xl shadow-lg bg-primary hover:bg-primary/90">
                                <Plus className="w-4 h-4 mr-2" /> New Scenario
                            </Button>
                        </div>
                        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                            {scenarios.map((scenario) => (
                                <Card key={scenario.id} className="bg-black/20 backdrop-blur-xl border-white/5 rounded-2xl overflow-hidden hover:border-white/20 hover:bg-black/40 transition-all flex flex-col group cursor-pointer" onClick={() => router.push(`/dashboard/automation/${scenario.id}?type=scenario`)}>
                                    <CardHeader className="pb-3 border-b border-white/5 bg-white/5">
                                        <div className="flex justify-between items-start">
                                            <div className="p-2.5 rounded-xl border border-white/10 bg-black/40">
                                                <Zap className="w-5 h-5 text-emerald-500" />
                                            </div>
                                            <Badge variant={scenario.enabled ? "default" : "secondary"} className="rounded-md">
                                                {scenario.enabled ? "Active" : "Draft"}
                                            </Badge>
                                        </div>
                                    </CardHeader>
                                    <CardContent className="pt-5 flex-1">
                                        <CardTitle className="text-lg mb-2 group-hover:text-primary transition-colors">{scenario.name}</CardTitle>
                                        <p className="text-sm text-muted-foreground line-clamp-2">{scenario.description || "No description provided."}</p>
                                    </CardContent>
                                    <CardFooter className="pt-4 pb-4 border-t border-white/5 flex justify-between items-center text-xs text-muted-foreground">
                                        <span>{scenario.actions.length} Actions</span>
                                        <span>Updated {formatDate(scenario.updated_at)}</span>
                                    </CardFooter>
                                </Card>
                            ))}
                            {scenarios.length === 0 && (
                                <div className="col-span-full py-12 text-center text-muted-foreground bg-black/10 rounded-2xl border border-white/5 border-dashed">
                                    <Zap className="w-8 h-8 mx-auto mb-3 opacity-20" />
                                    <p>No scenarios created yet. Build your first automation!</p>
                                </div>
                            )}
                        </div>
                    </TabsContent>

                    <TabsContent value="workflows" className="space-y-6">
                        <div className="flex justify-between items-center">
                            <h3 className="text-xl font-semibold tracking-tight">Your Workflows</h3>
                            <Button onClick={() => handleCreateNew("workflow")} className="rounded-xl shadow-lg bg-blue-600 hover:bg-blue-700 text-white">
                                <Plus className="w-4 h-4 mr-2" /> New Workflow
                            </Button>
                        </div>
                        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                            {workflows.map((workflow) => (
                                <Card key={workflow.id} className="bg-black/20 backdrop-blur-xl border-white/5 rounded-2xl overflow-hidden hover:border-white/20 hover:bg-black/40 transition-all flex flex-col group cursor-pointer" onClick={() => router.push(`/dashboard/automation/${workflow.id}?type=workflow`)}>
                                    <CardHeader className="pb-3 border-b border-white/5 bg-white/5">
                                        <div className="flex justify-between items-start">
                                            <div className="p-2.5 rounded-xl border border-white/10 bg-black/40">
                                                <WorkflowIcon className="w-5 h-5 text-blue-500" />
                                            </div>
                                            <Badge variant={workflow.enabled ? "default" : "secondary"} className="rounded-md">
                                                {workflow.enabled ? "Active" : "Draft"}
                                            </Badge>
                                        </div>
                                    </CardHeader>
                                    <CardContent className="pt-5 flex-1">
                                        <CardTitle className="text-lg mb-2 group-hover:text-blue-400 transition-colors">{workflow.name}</CardTitle>
                                        <p className="text-sm text-muted-foreground line-clamp-2">{workflow.description || "Complex multi-step workflow."}</p>
                                    </CardContent>
                                    <CardFooter className="pt-4 pb-4 border-t border-white/5 flex justify-between items-center text-xs text-muted-foreground">
                                        <span>v{workflow.version} • {workflow.steps.length} Steps</span>
                                        <span>Updated {formatDate(workflow.updated_at)}</span>
                                    </CardFooter>
                                </Card>
                            ))}
                            {workflows.length === 0 && (
                                <div className="col-span-full py-12 text-center text-muted-foreground bg-black/10 rounded-2xl border border-white/5 border-dashed">
                                    <WorkflowIcon className="w-8 h-8 mx-auto mb-3 opacity-20" />
                                    <p>No workflows created yet. Design complex logic processes.</p>
                                </div>
                            )}
                        </div>
                    </TabsContent>

                    <TabsContent value="rules" className="space-y-6">
                        <div className="grid grid-cols-1 gap-4">
                            {rules.map((rule) => (
                                <Card key={rule.id} className="bg-black/20 backdrop-blur-xl border-white/5 rounded-2xl flex items-center p-4 gap-6 hover:bg-white/5 transition-all group">
                                    <div className="p-3 bg-purple-500/10 text-purple-500 rounded-xl border border-purple-500/20">
                                        <ShieldCheck className="w-5 h-5" />
                                    </div>
                                    <div className="flex-1">
                                        <h4 className="font-semibold text-foreground group-hover:text-purple-400 transition-colors">{rule.name}</h4>
                                        <div className="text-sm text-muted-foreground flex items-center gap-3 mt-1">
                                            <span className="flex items-center gap-1"><GitBranch className="w-3 h-3" /> {rule.conditions.length} conditions</span>
                                            <span className="flex items-center gap-1"><Play className="w-3 h-3" /> {rule.actions.length} actions</span>
                                        </div>
                                    </div>
                                    <div className="flex items-center gap-3">
                                        <Badge variant={rule.enabled ? "default" : "secondary"}>{rule.enabled ? "Enabled" : "Disabled"}</Badge>
                                        <Button variant="ghost" size="icon" className="hover:bg-white/10 text-muted-foreground hover:text-white" onClick={() => handleDelete(rule.id, "rule")}>
                                            <Trash2 className="w-4 h-4 text-destructive opacity-50 hover:opacity-100 transition-opacity" />
                                        </Button>
                                    </div>
                                </Card>
                            ))}
                        </div>
                    </TabsContent>

                    <TabsContent value="executions" className="space-y-6">
                        <div className="grid grid-cols-1 gap-4">
                            {executions.slice(0, 10).map((exec) => (
                                <Card key={exec.execution_id} className="bg-black/20 backdrop-blur-xl border-white/5 rounded-2xl flex flex-col md:flex-row md:items-center p-4 gap-6">
                                    <div className="flex-1">
                                        <div className="flex items-center gap-3 font-mono text-sm px-3 py-1 bg-black/40 rounded-lg w-fit mb-2 border border-white/5">
                                            {exec.execution_id}
                                        </div>
                                        <div className="text-sm text-muted-foreground">
                                            Started {formatDate(exec.started_at)} • Steps: {exec.steps_executed}
                                        </div>
                                    </div>
                                    <Badge className="w-fit" variant={
                                        exec.state === "completed" ? "default" :
                                            exec.state === "failed" ? "destructive" :
                                                "secondary"
                                    }>
                                        {exec.state.toUpperCase()}
                                    </Badge>
                                </Card>
                            ))}
                        </div>
                    </TabsContent>

                </Tabs>
            </motion.div>
        </motion.div>
    )
}
