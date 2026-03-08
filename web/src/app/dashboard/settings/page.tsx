"use client"

import { useCallback, useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { Activity, DatabaseBackup, RefreshCw, Save, Shield, UserRound, Wrench } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Separator } from "@/components/ui/separator"
import { Switch } from "@/components/ui/switch"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { Textarea } from "@/components/ui/textarea"
import api, { getApiErrorMessage } from "@/lib/api"
import { useAuthStore } from "@/lib/store"
import { UsersTab } from "@/components/settings/users-tab"
import { toast } from "sonner"
import type { BackupResponse, HealthCheckResponse, ProbeStatusResponse } from "@/types/api"

function formatDate(value?: string | null) {
    if (!value) {
        return "Never"
    }

    return new Date(value).toLocaleString()
}

export default function SettingsPage() {
    const { user } = useAuthStore()

    const [currentPassword, setCurrentPassword] = useState("")
    const [newPassword, setNewPassword] = useState("")
    const [confirmPassword, setConfirmPassword] = useState("")
    const [isChangingPassword, setIsChangingPassword] = useState(false)

    const [health, setHealth] = useState<HealthCheckResponse | null>(null)
    const [liveness, setLiveness] = useState<ProbeStatusResponse | null>(null)
    const [readiness, setReadiness] = useState<ProbeStatusResponse | null>(null)
    const [metrics, setMetrics] = useState("")
    const [isRefreshingSystem, setIsRefreshingSystem] = useState(true)

    const [includeData, setIncludeData] = useState(false)
    const [maxRowsPerTable, setMaxRowsPerTable] = useState("100")
    const [latestBackup, setLatestBackup] = useState<BackupResponse | null>(null)
    const [isCreatingBackup, setIsCreatingBackup] = useState(false)

    const refreshSystem = useCallback(async () => {
        setIsRefreshingSystem(true)

        const [healthResult, livenessResult, readinessResult, metricsResult] = await Promise.allSettled([
            api.get<HealthCheckResponse>("/api/v1/system/health"),
            api.get<ProbeStatusResponse>("/api/v1/system/health/liveness"),
            api.get<ProbeStatusResponse>("/api/v1/system/health/readiness"),
            api.get<string>("/api/v1/system/metrics"),
        ])

        if (healthResult.status === "fulfilled") {
            setHealth(healthResult.value.data)
        }

        if (livenessResult.status === "fulfilled") {
            setLiveness(livenessResult.value.data)
        }

        if (readinessResult.status === "fulfilled") {
            setReadiness(readinessResult.value.data)
        }

        if (metricsResult.status === "fulfilled") {
            setMetrics(metricsResult.value.data)
        }

        if (
            healthResult.status === "rejected" &&
            livenessResult.status === "rejected" &&
            readinessResult.status === "rejected"
        ) {
            toast.error("Failed to refresh system status")
        }

        setIsRefreshingSystem(false)
    }, [])

    useEffect(() => {
        refreshSystem()
    }, [refreshSystem])

    const handleChangePassword = async () => {
        if (!currentPassword || !newPassword || !confirmPassword) {
            toast.error("Fill in all password fields")
            return
        }

        if (newPassword !== confirmPassword) {
            toast.error("New password confirmation does not match")
            return
        }

        setIsChangingPassword(true)

        try {
            await api.post<boolean>("/api/v1/auth/change-password", {
                current_password: currentPassword,
                new_password: newPassword,
            })

            toast.success("Password updated")
            setCurrentPassword("")
            setNewPassword("")
            setConfirmPassword("")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to change password"))
        } finally {
            setIsChangingPassword(false)
        }
    }

    const handleCreateBackup = async () => {
        setIsCreatingBackup(true)

        try {
            const parsedMaxRows = Number.parseInt(maxRowsPerTable, 10)
            const response = await api.post<BackupResponse>("/api/v1/system/backup", {
                include_data: includeData,
                max_rows_per_table: Number.isFinite(parsedMaxRows) ? parsedMaxRows : 100,
            })

            setLatestBackup(response.data)
            toast.success("Backup created")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create backup"))
        } finally {
            setIsCreatingBackup(false)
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
            <motion.div variants={itemVariants} className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
                <div>
                    <h2 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">Settings</h2>
                    <p className="text-muted-foreground mt-2">Manage your account, users and system operations.</p>
                </div>
                <Button variant="outline" onClick={refreshSystem} disabled={isRefreshingSystem}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh System
                </Button>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Tabs defaultValue="profile" className="space-y-6">
                    <TabsList className="bg-black/20 backdrop-blur-md border border-white/5 rounded-xl p-1">
                        <TabsTrigger value="profile">Profile</TabsTrigger>
                        <TabsTrigger value="users">Users</TabsTrigger>
                        <TabsTrigger value="system">System</TabsTrigger>
                        <TabsTrigger value="operations">Operations</TabsTrigger>
                    </TabsList>

                    <TabsContent value="profile" className="space-y-6">
                        <Card>
                            <CardHeader>
                                <CardTitle>User Profile</CardTitle>
                                <CardDescription>Current authenticated identity and security actions.</CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-6">
                                <div className="flex items-center gap-4">
                                    <div className="flex h-16 w-16 items-center justify-center rounded-full bg-primary/10 text-2xl font-bold text-primary">
                                        {user?.email?.[0].toUpperCase() || "U"}
                                    </div>
                                    <div>
                                        <h3 className="text-lg font-medium">{user?.name || user?.email || "User"}</h3>
                                        <p className="text-sm text-muted-foreground">{user?.email || "No email"}</p>
                                        <p className="text-sm capitalize text-muted-foreground">{user?.role || "viewer"}</p>
                                    </div>
                                </div>

                                <Separator />

                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="space-y-2">
                                        <Label htmlFor="profile-email" className="text-muted-foreground">Email Address</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="profile-email" value={user?.email || ""} disabled />
                                    </div>
                                    <div className="space-y-2">
                                        <Label htmlFor="profile-role" className="text-muted-foreground">Role</Label>
                                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" id="profile-role" value={user?.role || "viewer"} disabled />
                                    </div>
                                </div>

                                <Separator />

                                <div className="space-y-4">
                                    <div>
                                        <h3 className="text-lg font-medium">Change Password</h3>
                                        <p className="text-sm text-muted-foreground">
                                            Uses the authenticated backend endpoint `/api/v1/auth/change-password`.
                                        </p>
                                    </div>
                                    <div className="grid gap-4 md:grid-cols-3">
                                        <div className="space-y-2">
                                            <Label htmlFor="current-password" className="text-muted-foreground">Current Password</Label>
                                            <Input
                                                id="current-password"
                                                className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                                type="password"
                                                value={currentPassword}
                                                onChange={(event) => setCurrentPassword(event.target.value)}
                                            />
                                        </div>
                                        <div className="space-y-2">
                                            <Label htmlFor="new-password" className="text-muted-foreground">New Password</Label>
                                            <Input
                                                id="new-password"
                                                className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                                type="password"
                                                value={newPassword}
                                                onChange={(event) => setNewPassword(event.target.value)}
                                            />
                                        </div>
                                        <div className="space-y-2">
                                            <Label htmlFor="confirm-password" className="text-muted-foreground">Confirm New Password</Label>
                                            <Input
                                                id="confirm-password"
                                                className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                                type="password"
                                                value={confirmPassword}
                                                onChange={(event) => setConfirmPassword(event.target.value)}
                                            />
                                        </div>
                                    </div>
                                    <Button onClick={handleChangePassword} disabled={isChangingPassword}>
                                        <Save className="mr-2 h-4 w-4" />
                                        Update Password
                                    </Button>
                                </div>
                            </CardContent>
                        </Card>
                    </TabsContent>

                    <TabsContent value="users">
                        <Card>
                            <CardHeader>
                                <CardTitle>User Management</CardTitle>
                                <CardDescription>
                                    Manage access, roles, password resets and activation status.
                                </CardDescription>
                            </CardHeader>
                            <CardContent>
                                <UsersTab />
                            </CardContent>
                        </Card>
                    </TabsContent>

                    <TabsContent value="system" className="space-y-6">
                        <div className="grid gap-4 md:grid-cols-4">
                            <Card>
                                <CardHeader className="pb-2">
                                    <CardDescription>Health</CardDescription>
                                    <CardTitle className="flex items-center gap-2 text-xl">
                                        <Shield className="h-4 w-4" />
                                        {health?.status || "unknown"}
                                    </CardTitle>
                                </CardHeader>
                            </Card>
                            <Card>
                                <CardHeader className="pb-2">
                                    <CardDescription>Liveness</CardDescription>
                                    <CardTitle className="flex items-center gap-2 text-xl">
                                        <Activity className="h-4 w-4" />
                                        {liveness?.status || "unknown"}
                                    </CardTitle>
                                </CardHeader>
                            </Card>
                            <Card>
                                <CardHeader className="pb-2">
                                    <CardDescription>Readiness</CardDescription>
                                    <CardTitle className="flex items-center gap-2 text-xl">
                                        <Wrench className="h-4 w-4" />
                                        {readiness?.status || "unknown"}
                                    </CardTitle>
                                </CardHeader>
                            </Card>
                            <Card>
                                <CardHeader className="pb-2">
                                    <CardDescription>Uptime</CardDescription>
                                    <CardTitle>{health ? `${Math.round(health.uptime_seconds)}s` : "-"}</CardTitle>
                                </CardHeader>
                            </Card>
                        </div>

                        <Card>
                            <CardHeader>
                                <CardTitle>System Dependencies</CardTitle>
                                <CardDescription>Backend health check dependencies and version metadata.</CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-4">
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="rounded-md border p-4 text-sm">
                                        <div>Version: {health?.version || "-"}</div>
                                        <div>Timestamp: {formatDate(health?.timestamp)}</div>
                                    </div>
                                    <div className="rounded-md border p-4 text-sm">
                                        <div>Total dependencies: {health?.dependencies.length || 0}</div>
                                        <div>Last refresh: {isRefreshingSystem ? "Refreshing..." : "Ready"}</div>
                                    </div>
                                </div>

                                <div className="grid gap-4">
                                    {health?.dependencies.length ? (
                                        health.dependencies.map((dependency) => (
                                            <div key={dependency.name} className="flex items-center justify-between rounded-md border p-4">
                                                <div>
                                                    <div className="font-medium">{dependency.name}</div>
                                                    <div className="text-sm text-muted-foreground">
                                                        {dependency.message || "No message"}
                                                    </div>
                                                </div>
                                                <div className="text-right">
                                                    <Badge variant={dependency.status === "healthy" ? "default" : "secondary"}>
                                                        {dependency.status}
                                                    </Badge>
                                                    <div className="mt-2 text-xs text-muted-foreground">
                                                        {dependency.response_time_ms ?? "-"} ms
                                                    </div>
                                                </div>
                                            </div>
                                        ))
                                    ) : (
                                        <div className="rounded-md border border-dashed p-4 text-sm text-muted-foreground">
                                            No dependency data available.
                                        </div>
                                    )}
                                </div>
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Prometheus Metrics</CardTitle>
                                <CardDescription>Raw metrics text exposed by `/api/v1/system/metrics`.</CardDescription>
                            </CardHeader>
                            <CardContent>
                                <Textarea value={metrics} readOnly rows={16} className="bg-black/20 backdrop-blur-md rounded-xl border-white/5 font-mono text-xs resize-none" />
                            </CardContent>
                        </Card>
                    </TabsContent>

                    <TabsContent value="operations" className="space-y-6">
                        <Card>
                            <CardHeader>
                                <CardTitle>Create Backup</CardTitle>
                                <CardDescription>Generate a JSON backup snapshot from the backend system endpoint.</CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-6">
                                <div className="grid gap-4 md:grid-cols-[1fr_220px]">
                                    <div className="space-y-2">
                                        <Label htmlFor="backup-max-rows" className="text-muted-foreground">Max Rows Per Table</Label>
                                        <Input
                                            id="backup-max-rows"
                                            className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5"
                                            value={maxRowsPerTable}
                                            onChange={(event) => setMaxRowsPerTable(event.target.value)}
                                        />
                                    </div>
                                    <div className="flex items-center justify-between rounded-md border px-4 py-3">
                                        <div>
                                            <div className="font-medium">Include sampled rows</div>
                                            <div className="text-sm text-muted-foreground">Embed limited table data in the export.</div>
                                        </div>
                                        <Switch checked={includeData} onCheckedChange={setIncludeData} />
                                    </div>
                                </div>

                                <Button onClick={handleCreateBackup} disabled={isCreatingBackup}>
                                    <DatabaseBackup className="mr-2 h-4 w-4" />
                                    Create Backup
                                </Button>
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Latest Backup Result</CardTitle>
                                <CardDescription>Summary of the most recent backup created from this UI session.</CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-4">
                                {latestBackup ? (
                                    <>
                                        <div className="grid gap-4 md:grid-cols-2">
                                            <div className="rounded-md border p-4 text-sm">
                                                <div>ID: {latestBackup.backup_id}</div>
                                                <div>Created: {formatDate(latestBackup.created_at)}</div>
                                                <div>Path: {latestBackup.file_path}</div>
                                            </div>
                                            <div className="rounded-md border p-4 text-sm">
                                                <div>Include data: {latestBackup.include_data ? "yes" : "no"}</div>
                                                <div>Redis connected: {latestBackup.redis_connected ? "yes" : "no"}</div>
                                                <div>NATS connected: {latestBackup.nats_connected ? "yes" : "no"}</div>
                                            </div>
                                        </div>

                                        <div className="grid gap-3">
                                            {latestBackup.tables.map((table) => (
                                                <div key={table.table} className="flex items-center justify-between rounded-md border p-4 text-sm">
                                                    <span>{table.table}</span>
                                                    <span className="text-muted-foreground">{table.row_count} rows</span>
                                                </div>
                                            ))}
                                        </div>

                                        {latestBackup.warnings.length > 0 ? (
                                            <div className="rounded-md border border-amber-500/40 bg-amber-500/5 p-4 text-sm">
                                                {latestBackup.warnings.map((warning) => (
                                                    <div key={warning}>{warning}</div>
                                                ))}
                                            </div>
                                        ) : null}
                                    </>
                                ) : (
                                    <div className="rounded-md border border-dashed p-4 text-sm text-muted-foreground">
                                        No backup created yet from the settings page.
                                    </div>
                                )}
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Operational Notes</CardTitle>
                                <CardDescription>Quick context from the live backend state.</CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-3 text-sm text-muted-foreground">
                                <div className="flex items-center gap-2">
                                    <UserRound className="h-4 w-4" />
                                    Use the Users tab for create, update, password reset and activation status.
                                </div>
                                <div className="flex items-center gap-2">
                                    <Shield className="h-4 w-4" />
                                    Health and metrics values above are fetched directly from backend endpoints.
                                </div>
                                <div className="flex items-center gap-2">
                                    <DatabaseBackup className="h-4 w-4" />
                                    Backups are written server-side and the returned file path is shown here.
                                </div>
                            </CardContent>
                        </Card>
                    </TabsContent>
                </Tabs>
            </motion.div>
        </motion.div>
    )
}
