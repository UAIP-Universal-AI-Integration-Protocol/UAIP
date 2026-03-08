"use client"

import { useEffect, useState } from "react"
import { X, Check } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import type { Node } from "@xyflow/react"
import type { BlockData } from "./custom-nodes"

interface PropertiesPanelProps {
    node: Node | null
    onClose: () => void
    onUpdateNode: (nodeId: string, data: Partial<BlockData>) => void
}

export function PropertiesPanel({ node, onClose, onUpdateNode }: PropertiesPanelProps) {
    const [label, setLabel] = useState("")
    const [description, setDescription] = useState("")
    const [configJson, setConfigJson] = useState("")

    // Sync state when selected node changes
    useEffect(() => {
        if (node) {
            const data = node.data as BlockData
            setLabel(data.label || "")
            setDescription(data.description || "")
            // Try to extract extra custom configuration to show as JSON
            const { label: _l, description: _d, icon: _i, status: _s, ...rest } = data
            setConfigJson(Object.keys(rest).length > 0 ? JSON.stringify(rest, null, 2) : "{\n  \n}")
        }
    }, [node])

    if (!node) return null

    const handleSave = () => {
        let parsedConfig = {}
        try {
            if (configJson.trim()) {
                parsedConfig = JSON.parse(configJson)
            }
        } catch (error) {
            // Soft fail, don't update invalid JSON parameters
            console.error("Invalid JSON configuration", error)
        }

        onUpdateNode(node.id, {
            label,
            description,
            ...parsedConfig
        })
    }

    return (
        <aside className="w-80 bg-black/40 backdrop-blur-xl border-l border-white/5 flex flex-col h-full shadow-2xl z-20 shrink-0 absolute right-0 top-0 bottom-0">
            <div className="p-4 border-b border-white/5 flex items-center justify-between">
                <div>
                    <h3 className="font-semibold text-foreground tracking-tight">Block Properties</h3>
                    <p className="text-xs text-muted-foreground mt-0.5 font-mono">ID: {node.id}</p>
                </div>
                <Button variant="ghost" size="icon" className="h-8 w-8 rounded-full hover:bg-white/10" onClick={onClose}>
                    <X className="w-4 h-4 text-muted-foreground" />
                </Button>
            </div>

            <div className="flex-1 overflow-y-auto p-5 space-y-6">
                <div className="space-y-4">
                    <div className="space-y-2">
                        <Label htmlFor="node-label" className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Node Label</Label>
                        <Input
                            id="node-label"
                            className="bg-black/20 backdrop-blur-md rounded-xl h-10 border-white/5 font-medium"
                            value={label}
                            onChange={(e) => setLabel(e.target.value)}
                        />
                    </div>

                    <div className="space-y-2">
                        <Label htmlFor="node-desc" className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Description</Label>
                        <Textarea
                            id="node-desc"
                            className="bg-black/20 backdrop-blur-md rounded-xl border-white/5 resize-none h-20 text-sm"
                            value={description}
                            onChange={(e) => setDescription(e.target.value)}
                        />
                    </div>

                    <div className="space-y-2 pt-4 border-t border-white/5">
                        <Label htmlFor="node-config" className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Configuration (JSON)</Label>
                        <Textarea
                            id="node-config"
                            className="bg-black/20 backdrop-blur-md rounded-xl border-white/5 resize-none h-48 font-mono text-xs"
                            value={configJson}
                            onChange={(e) => setConfigJson(e.target.value)}
                        />
                        <p className="text-[10px] text-muted-foreground leading-relaxed mt-1">
                            Use this JSON to pass parameters specific to the trigger or action (e.g. "path", "message").
                        </p>
                    </div>
                </div>
            </div>

            <div className="p-4 border-t border-white/5 bg-background/20 backdrop-blur-md">
                <Button onClick={handleSave} className="w-full rounded-xl bg-primary hover:bg-primary/90 text-primary-foreground shadow-lg shadow-primary/20 transition-all">
                    <Check className="w-4 h-4 mr-2" />
                    Apply Changes
                </Button>
            </div>
        </aside>
    )
}
