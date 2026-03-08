"use client"

import React, { useCallback, useRef, useState } from "react"
import {
    ReactFlow,
    ReactFlowProvider,
    addEdge,
    useNodesState,
    useEdgesState,
    Controls,
    Background,
    BackgroundVariant,
    Panel,
    type Connection,
    type Edge,
    type Node,
} from "@xyflow/react"
import '@xyflow/react/dist/style.css'

import { FlowSidebar } from "./sidebar"
import { PropertiesPanel } from "./properties-panel"
import { TriggerNode, ActionNode, ConditionNode, type BlockData } from "./custom-nodes"
import { Save, Play, RefreshCw } from "lucide-react"
import { Button } from "@/components/ui/button"

const nodeTypes = {
    triggerNode: TriggerNode,
    actionNode: ActionNode,
    conditionNode: ConditionNode,
}

let id = 0
const getId = () => `node_${id++}`

interface FlowEditorProps {
    programId?: string
    programType?: "scenario" | "workflow"
}

export function FlowEditor({ programId, programType }: FlowEditorProps) {
    const reactFlowWrapper = useRef<HTMLDivElement>(null)
    const [nodes, setNodes, onNodesChange] = useNodesState<Node>([])
    const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>([])
    const [reactFlowInstance, setReactFlowInstance] = useState<any>(null)

    const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null)

    const onConnect = useCallback(
        (params: Connection) => setEdges((eds) => addEdge({ ...params, animated: true, type: 'default' }, eds)),
        [setEdges],
    )

    const onDragOver = useCallback((event: React.DragEvent<HTMLDivElement>) => {
        event.preventDefault()
        event.dataTransfer.dropEffect = "move"
    }, [])

    const onDrop = useCallback(
        (event: React.DragEvent<HTMLDivElement>) => {
            event.preventDefault()

            if (!reactFlowInstance || !reactFlowWrapper.current) return

            const type = event.dataTransfer.getData("application/reactflow")

            // Check if trying to drop an unknown type
            if (typeof type === "undefined" || !type) {
                return
            }

            const reactFlowBounds = reactFlowWrapper.current.getBoundingClientRect()

            const position = reactFlowInstance.screenToFlowPosition({
                x: event.clientX,
                y: event.clientY,
            })

            let initialData: BlockData = { label: 'New Block' }

            if (type === 'triggerNode') {
                initialData = { label: 'Event Trigger', description: 'Starts the automation scenario', icon: 'zap' }
            } else if (type === 'actionNode') {
                initialData = { label: 'Execute Action', description: 'Performs a specific task', icon: 'zap' }
            } else if (type === 'conditionNode') {
                initialData = { label: 'Condition logic', description: 'Splits path on valid rule evaluation' }
            }

            const newNode: Node = {
                id: getId(),
                type,
                position,
                data: initialData,
            }

            setNodes((nds) => nds.concat(newNode))
        },
        [reactFlowInstance, setNodes],
    )

    const onNodeClick = useCallback((_: React.MouseEvent, node: Node) => {
        setSelectedNodeId(node.id)
    }, [])

    const onPaneClick = useCallback(() => {
        setSelectedNodeId(null)
    }, [])

    const handleUpdateNode = useCallback((nodeId: string, dataUpdate: Partial<BlockData>) => {
        setNodes((nds) =>
            nds.map((node) => {
                if (node.id === nodeId) {
                    return {
                        ...node,
                        data: {
                            ...node.data,
                            ...dataUpdate
                        }
                    }
                }
                return node
            })
        )
    }, [setNodes])

    const selectedNode = selectedNodeId ? nodes.find(n => n.id === selectedNodeId) || null : null

    return (
        <div className="flex h-[calc(100vh-10rem)] w-full rounded-2xl overflow-hidden border border-white/5 shadow-2xl bg-black/20">
            <ReactFlowProvider>
                <FlowSidebar />

                <div className="flex-1 relative" ref={reactFlowWrapper}>
                    <ReactFlow
                        nodes={nodes}
                        edges={edges}
                        onNodesChange={onNodesChange}
                        onEdgesChange={onEdgesChange}
                        onConnect={onConnect}
                        onInit={setReactFlowInstance}
                        onDrop={onDrop}
                        onDragOver={onDragOver}
                        onNodeClick={onNodeClick}
                        onPaneClick={onPaneClick}
                        nodeTypes={nodeTypes}
                        className="bg-background/80"
                        fitView
                    >
                        <Background color="#ffffff" variant={BackgroundVariant.Dots} gap={24} size={1} className="opacity-10" />
                        <Controls className="bg-black/60 backdrop-blur-md border border-white/10 rounded-xl overflow-hidden fill-white" />

                        <Panel position="top-right" className="m-4 flex gap-2">
                            <Button variant="outline" size="sm" className="bg-black/40 backdrop-blur-xl border-white/5 rounded-xl hover:bg-white/10">
                                <RefreshCw className="w-4 h-4 mr-2" />
                                Reset
                            </Button>
                            <Button size="sm" className="bg-primary hover:bg-primary/90 rounded-xl shadow-lg shadow-primary/20">
                                <Save className="w-4 h-4 mr-2" />
                                Save & Deploy
                            </Button>
                            <Button size="sm" variant="secondary" className="rounded-xl border border-white/10 shadow-lg">
                                <Play className="w-4 h-4 mr-2 text-emerald-500" />
                                Test Run
                            </Button>
                        </Panel>

                    </ReactFlow>

                    {/* Properties Panel Overlay */}
                    <div className="absolute inset-y-0 right-0 pointer-events-none">
                        <div className={`h-full transform transition-transform duration-300 ease-in-out pointer-events-auto ${selectedNodeId ? 'translate-x-0' : 'translate-x-full'}`}>
                            <PropertiesPanel
                                node={selectedNode}
                                onClose={() => setSelectedNodeId(null)}
                                onUpdateNode={handleUpdateNode}
                            />
                        </div>
                    </div>
                </div>
            </ReactFlowProvider>
        </div>
    )
}
