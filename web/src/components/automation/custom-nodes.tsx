"use client"

import { Handle, Position, type NodeProps } from "@xyflow/react"
import { PlayCircle, Zap, GitBranch, AlertCircle, Settings2 } from "lucide-react"

export type BlockData = {
    label: string
    description?: string
    icon?: string
    status?: "idle" | "running" | "success" | "error"
    [key: string]: any
}

function getIcon(type: string, dataIcon?: string) {
    if (dataIcon === "zap") return <Zap className="w-4 h-4 text-amber-500" />
    if (dataIcon === "alert") return <AlertCircle className="w-4 h-4 text-destructive" />
    if (dataIcon === "settings") return <Settings2 className="w-4 h-4 text-muted-foreground" />

    switch (type) {
        case "triggerNode":
            return <PlayCircle className="w-4 h-4 text-emerald-500" />
        case "actionNode":
            return <Zap className="w-4 h-4 text-blue-500" />
        case "conditionNode":
            return <GitBranch className="w-4 h-4 text-purple-500" />
        default:
            return <Settings2 className="w-4 h-4 text-muted-foreground" />
    }
}

const BaseNode = ({
    data,
    selected,
    type,
    isTrigger = false,
    isEnd = false,
}: NodeProps & { isTrigger?: boolean; isEnd?: boolean }) => {
    const blockData = data as BlockData

    return (
        <div
            className={`
                relative min-w-[240px] rounded-xl border p-4 transition-all duration-200
                bg-black/40 backdrop-blur-xl shadow-xl
                ${selected ? "border-primary ring-1 ring-primary/50" : "border-white/10 hover:border-white/20"}
            `}
        >
            {/* Connection Handles */}
            {!isTrigger && (
                <Handle
                    type="target"
                    position={Position.Top}
                    className="w-3 h-3 bg-muted-foreground border-2 border-background"
                />
            )}

            <div className="flex items-start gap-3">
                <div className="mt-0.5 p-2 rounded-lg bg-white/5 border border-white/5">
                    {getIcon(type, blockData.icon)}
                </div>
                <div className="flex-1 min-w-0">
                    <div className="text-sm font-semibold tracking-tight truncate text-foreground">
                        {blockData.label}
                    </div>
                    {blockData.description && (
                        <div className="text-xs text-muted-foreground mt-1 line-clamp-2">
                            {blockData.description}
                        </div>
                    )}
                </div>
            </div>

            {blockData.status && (
                <div className="absolute top-2 right-2">
                    <span className="flex h-2 w-2">
                        {blockData.status === "running" && (
                            <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-blue-400 opacity-75"></span>
                        )}
                        <span className={`relative inline-flex rounded-full h-2 w-2 ${blockData.status === "success" ? "bg-emerald-500" :
                                blockData.status === "error" ? "bg-destructive" :
                                    blockData.status === "running" ? "bg-blue-500" :
                                        "bg-muted"
                            }`}></span>
                    </span>
                </div>
            )}

            {!isEnd && (
                <Handle
                    type="source"
                    position={Position.Bottom}
                    className="w-3 h-3 bg-primary border-2 border-background"
                />
            )}
        </div>
    )
}

export const TriggerNode = (props: NodeProps) => <BaseNode {...props} isTrigger />
export const ActionNode = (props: NodeProps) => <BaseNode {...props} />
export const ConditionNode = (props: NodeProps) => (
    <div className="relative">
        <BaseNode {...props} isEnd />
        {/* Condition nodes have multiple outputs usually, left for false, right for true, or multiple custom */}
        <Handle
            id="true"
            type="source"
            position={Position.Right}
            className="w-3 h-3 bg-emerald-500 border-2 border-background top-1/2"
        />
        <Handle
            id="false"
            type="source"
            position={Position.Left}
            className="w-3 h-3 bg-destructive border-2 border-background top-1/2"
        />
        <Handle
            type="target"
            position={Position.Top}
            className="w-3 h-3 bg-muted-foreground border-2 border-background"
        />
    </div>
)
