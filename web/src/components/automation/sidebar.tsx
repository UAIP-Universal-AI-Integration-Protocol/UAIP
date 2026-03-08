"use client"

import { PlayCircle, Zap, GitBranch, GripVertical } from "lucide-react"

export function FlowSidebar() {
    const onDragStart = (event: React.DragEvent<HTMLDivElement>, nodeType: string) => {
        event.dataTransfer.setData("application/reactflow", nodeType)
        event.dataTransfer.effectAllowed = "move"
    }

    return (
        <aside className="w-64 bg-black/40 backdrop-blur-xl border-l border-white/5 flex flex-col h-full shadow-2xl z-10 shrink-0">
            <div className="p-4 border-b border-white/5">
                <h3 className="font-semibold text-foreground tracking-tight">Automation Nodes</h3>
                <p className="text-xs text-muted-foreground mt-1">Drag and drop nodes to build your workflow scenario.</p>
            </div>

            <div className="flex-1 overflow-y-auto p-4 space-y-4">
                <div className="space-y-2">
                    <h4 className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Triggers</h4>
                    <div
                        className="flex items-center gap-3 p-3 rounded-xl border border-white/5 bg-white/5 hover:bg-white/10 hover:border-white/20 transition-all cursor-grab active:cursor-grabbing group"
                        onDragStart={(event) => onDragStart(event, "triggerNode")}
                        draggable
                    >
                        <GripVertical className="w-4 h-4 text-muted-foreground opacity-50 group-hover:opacity-100 transition-opacity" />
                        <div className="p-1.5 rounded-lg bg-emerald-500/10 text-emerald-500 border border-emerald-500/20">
                            <PlayCircle className="w-4 h-4" />
                        </div>
                        <span className="text-sm font-medium">Trigger Event</span>
                    </div>
                </div>

                <div className="space-y-2">
                    <h4 className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Flow Control</h4>
                    <div
                        className="flex items-center gap-3 p-3 rounded-xl border border-white/5 bg-white/5 hover:bg-white/10 hover:border-white/20 transition-all cursor-grab active:cursor-grabbing group"
                        onDragStart={(event) => onDragStart(event, "conditionNode")}
                        draggable
                    >
                        <GripVertical className="w-4 h-4 text-muted-foreground opacity-50 group-hover:opacity-100 transition-opacity" />
                        <div className="p-1.5 rounded-lg bg-purple-500/10 text-purple-500 border border-purple-500/20">
                            <GitBranch className="w-4 h-4" />
                        </div>
                        <span className="text-sm font-medium">Condition</span>
                    </div>
                </div>

                <div className="space-y-2">
                    <h4 className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Actions</h4>
                    <div
                        className="flex items-center gap-3 p-3 rounded-xl border border-white/5 bg-white/5 hover:bg-white/10 hover:border-white/20 transition-all cursor-grab active:cursor-grabbing group"
                        onDragStart={(event) => onDragStart(event, "actionNode")}
                        draggable
                    >
                        <GripVertical className="w-4 h-4 text-muted-foreground opacity-50 group-hover:opacity-100 transition-opacity" />
                        <div className="p-1.5 rounded-lg bg-blue-500/10 text-blue-500 border border-blue-500/20">
                            <Zap className="w-4 h-4" />
                        </div>
                        <span className="text-sm font-medium">Execute Action</span>
                    </div>
                </div>
            </div>
        </aside>
    )
}
