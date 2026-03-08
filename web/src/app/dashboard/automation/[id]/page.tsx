"use client"

import { use, useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { useRouter, useSearchParams } from "next/navigation"
import { ArrowLeft, Loader2, Workflow as WorkflowIcon, Zap } from "lucide-react"

import api from "@/lib/api"
import { Button } from "@/components/ui/button"
import { FlowEditor } from "@/components/automation/flow-editor"
import { toast } from "sonner"
import type { Scenario, Workflow } from "@/types/api"

export default function AutomationWorkspacePage({ params }: { params: Promise<{ id: string }> }) {
    const router = useRouter()
    const searchParams = useSearchParams()

    // params is a Promise in Next.js 15+ dynamic routes, we unwrap it natively if needed, but since it's a client component we use `use(params)`
    const resolvedParams = use(params)
    const programId = resolvedParams.id
    const programType = searchParams.get("type") || "scenario" // "scenario" or "workflow"

    const [isLoading, setIsLoading] = useState(true)
    const [programName, setProgramName] = useState("")

    useEffect(() => {
        const fetchProgramDetails = async () => {
            setIsLoading(true)
            try {
                if (programType === "scenario") {
                    const res = await api.get<{ scenarios: Scenario[] }>(`/api/v1/scenarios`)
                    const scenario = res.data.scenarios.find(s => s.id === programId)
                    if (scenario) setProgramName(scenario.name)
                    else throw new Error("Scenario not found")
                } else {
                    const res = await api.get<{ workflows: Workflow[] }>(`/api/v1/automation/workflows`)
                    const workflow = res.data.workflows.find(w => w.id === programId)
                    if (workflow) setProgramName(workflow.name)
                    else throw new Error("Workflow not found")
                }
            } catch (error) {
                console.error("Failed to fetch program details:", error)
                toast.error("Program not found or failed to load")
                router.push("/dashboard/automation")
            } finally {
                setIsLoading(false)
            }
        }

        if (programId) {
            fetchProgramDetails()
        }
    }, [programId, programType, router])

    const containerVariants: Variants = {
        hidden: { opacity: 0 },
        show: {
            opacity: 1,
            transition: { staggerChildren: 0.1 }
        }
    }

    const itemVariants: Variants = {
        hidden: { opacity: 0, y: 10 },
        show: { opacity: 1, y: 0, transition: { type: "spring", stiffness: 300, damping: 24 } }
    }

    if (isLoading) {
        return (
            <div className="flex h-full items-center justify-center bg-background/50">
                <Loader2 className="w-8 h-8 animate-spin text-primary" />
            </div>
        )
    }

    return (
        <motion.div
            initial="hidden"
            animate="show"
            variants={containerVariants}
            className="flex flex-col h-full bg-background/50"
        >
            {/* Header / Topbar Workspace */}
            <motion.div variants={itemVariants} className="flex items-center gap-4 px-6 py-4 border-b border-white/5 bg-black/20 backdrop-blur-md shrink-0">
                <Button variant="ghost" size="icon" className="h-9 w-9 rounded-full hover:bg-white/10" onClick={() => router.push("/dashboard/automation")}>
                    <ArrowLeft className="w-4 h-4 text-muted-foreground" />
                </Button>

                <div className="flex-1 flex items-center gap-3">
                    <div className="p-2 rounded-xl border border-white/10 bg-black/40">
                        {programType === "scenario" ? (
                            <Zap className="w-4 h-4 text-emerald-500" />
                        ) : (
                            <WorkflowIcon className="w-4 h-4 text-blue-500" />
                        )}
                    </div>
                    <div>
                        <h1 className="text-xl font-bold tracking-tight text-foreground leading-none">{programName || "Untitled Program"}</h1>
                        <p className="text-xs text-muted-foreground mt-1 capitalize font-medium">{programType}</p>
                    </div>
                </div>
            </motion.div>

            {/* Canvas Editor */}
            <motion.div variants={itemVariants} className="flex-1 overflow-hidden p-6 relative">
                {/* 
                    Pass down the programId to the Editor so it can load the specific JSON blocks 
                    and handle saves directly to the backend.
                */}
                <FlowEditor programId={programId} programType={programType as "scenario" | "workflow"} />
            </motion.div>
        </motion.div>
    )
}
