"use client"

import { useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { DatabaseBackup, RefreshCw, ShieldCheck, Users } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { toast } from "sonner"
import type { BackupResponse, HealthCheckResponse, UserInfo, UserListResponse } from "@/types/api"

export default function SecurityPage() {
    const [health, setHealth] = useState<HealthCheckResponse | null>(null)
    const [users, setUsers] = useState<UserInfo[]>([])
    const [backup, setBackup] = useState<BackupResponse | null>(null)
    const [includeData, setIncludeData] = useState(false)
    const [maxRows, setMaxRows] = useState("100")
    const [isLoading, setIsLoading] = useState(true)
    const [isSubmitting, setIsSubmitting] = useState(false)

    const refresh = async () => {
        setIsLoading(true)
        try {
            const [healthResponse, usersResponse] = await Promise.all([
                api.get<HealthCheckResponse>("/api/v1/system/health"),
                api.get<UserListResponse>("/api/v1/users"),
            ])

            setHealth(healthResponse.data)
            setUsers(usersResponse.data.users)
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to load security data"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refresh()
    }, [])

    const handleToggleUser = async (user: UserInfo) => {
        try {
            await api.post(`/api/v1/users/${user.id}/status`, {
                active: !user.active,
            })
            toast.success(`User ${user.active ? "disabled" : "enabled"}`)
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to update user status"))
        }
    }

    const handleBackup = async () => {
        setIsSubmitting(true)
        try {
            const response = await api.post<BackupResponse>("/api/v1/system/backup", {
                include_data: includeData,
                max_rows_per_table: Number(maxRows),
            })
            setBackup(response.data)
            toast.success("Backup created")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create backup"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const adminCount = users.filter((user) => user.role === "admin" && user.active).length
    const inactiveCount = users.filter((user) => !user.active).length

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
            <motion.div variants={itemVariants} className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
                <div>
                    <h2 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">Security Center</h2>
                    <p className="text-muted-foreground mt-2">
                        Operational security view backed by health, user and backup endpoints.
                    </p>
                </div>
                <div className="flex items-center gap-2">
                    <Badge variant="outline" className="px-3 py-1 bg-black/20 backdrop-blur-md border-white/5">
                        <ShieldCheck className="w-4 h-4 mr-2" />
                        {health?.status ?? "unknown"}
                    </Badge>
                    <Button variant="outline" onClick={refresh} disabled={isLoading}>
                        <RefreshCw className="mr-2 h-4 w-4" />
                        Refresh
                    </Button>
                </div>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-4 md:grid-cols-4">
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Security Posture</CardDescription>
                        <CardTitle>{health?.status ?? "unknown"}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Admins</CardDescription>
                        <CardTitle>{adminCount}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Inactive Users</CardDescription>
                        <CardTitle>{inactiveCount}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Dependencies</CardDescription>
                        <CardTitle>{health?.dependencies.length ?? 0}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[1.2fr_0.8fr]">
                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2">
                            <Users className="h-5 w-5" />
                            Access Control
                        </CardTitle>
                        <CardDescription>Quick status toggles for users already managed by the backend.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {users.length === 0 ? (
                            <div className="text-sm text-muted-foreground">No users found.</div>
                        ) : (
                            users.map((user) => (
                                <div key={user.id} className="flex flex-col gap-3 rounded-lg border p-4 md:flex-row md:items-center md:justify-between">
                                    <div>
                                        <div className="font-medium">{user.name}</div>
                                        <div className="text-xs text-muted-foreground">{user.email}</div>
                                        <div className="mt-1 flex items-center gap-2">
                                            <Badge variant="secondary">{user.role}</Badge>
                                            <Badge variant={user.active ? "default" : "secondary"}>
                                                {user.active ? "active" : "inactive"}
                                            </Badge>
                                        </div>
                                    </div>
                                    <Button variant="outline" onClick={() => handleToggleUser(user)}>
                                        {user.active ? "Disable" : "Enable"}
                                    </Button>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <div className="grid gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2">
                                <ShieldCheck className="h-5 w-5" />
                                Dependency Health
                            </CardTitle>
                            <CardDescription>Live system dependency checks from `/api/v1/system/health`.</CardDescription>
                        </CardHeader>
                        <CardContent className="grid gap-3">
                            {health?.dependencies.map((dependency) => (
                                <div key={dependency.name} className="flex items-center justify-between rounded-lg border p-3 text-sm">
                                    <div>
                                        <div className="font-medium">{dependency.name}</div>
                                        <div className="text-xs text-muted-foreground">{dependency.message ?? "No detail"}</div>
                                    </div>
                                    <Badge variant={dependency.status === "healthy" ? "default" : "secondary"}>
                                        {dependency.status}
                                    </Badge>
                                </div>
                            ))}
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2">
                                <DatabaseBackup className="h-5 w-5" />
                                System Backup
                            </CardTitle>
                            <CardDescription>Create a backup snapshot through the backend API.</CardDescription>
                        </CardHeader>
                        <CardContent className="grid gap-4">
                            <div className="flex items-center justify-between rounded-lg border p-4">
                                <div className="space-y-1">
                                    <Label htmlFor="include-data">Include sampled data</Label>
                                    <p className="text-xs text-muted-foreground">Adds sample rows for each exported table.</p>
                                </div>
                                <Switch id="include-data" checked={includeData} onCheckedChange={setIncludeData} />
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="max-rows" className="text-muted-foreground">Max rows per table</Label>
                                <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="max-rows" value={maxRows} onChange={(event) => setMaxRows(event.target.value)} />
                            </div>
                            <Button onClick={handleBackup} disabled={isSubmitting}>
                                Create Backup
                            </Button>
                            {backup ? (
                                <div className="rounded-lg border p-4 text-sm">
                                    <div className="font-medium break-all">{backup.file_path}</div>
                                    <div className="text-muted-foreground">Tables: {backup.tables.length}</div>
                                    <div className="text-muted-foreground">Redis: {backup.redis_connected ? "connected" : "offline"}</div>
                                    <div className="text-muted-foreground">NATS: {backup.nats_connected ? "connected" : "offline"}</div>
                                </div>
                            ) : null}
                        </CardContent>
                    </Card>
                </div>
            </motion.div>
        </motion.div>
    )
}
