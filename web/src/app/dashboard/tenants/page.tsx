"use client"

import { useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { Building2, RefreshCw } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { parseJsonObject } from "@/lib/json"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"
import type { TenantInfo, TenantListResponse } from "@/types/api"

const DEFAULT_SETTINGS = `{
  "region": "eu-west",
  "profile": "default"
}`

export default function TenantsPage() {
    const [tenants, setTenants] = useState<TenantInfo[]>([])
    const [selectedTenantId, setSelectedTenantId] = useState("")
    const [isLoading, setIsLoading] = useState(true)
    const [isSubmitting, setIsSubmitting] = useState(false)

    const [slug, setSlug] = useState("")
    const [name, setName] = useState("")
    const [settings, setSettings] = useState(DEFAULT_SETTINGS)
    const [status, setStatus] = useState<TenantInfo["status"]>("active")

    const refresh = async () => {
        setIsLoading(true)
        try {
            const response = await api.get<TenantListResponse>("/api/v1/tenants")
            setTenants(response.data.tenants)
            setSelectedTenantId((current) => current || response.data.tenants[0]?.id || "")
        } catch (error) {
            setTenants([])
            toast.error(getApiErrorMessage(error, "Failed to load tenants"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refresh()
    }, [])

    useEffect(() => {
        const tenant = tenants.find((item) => item.id === selectedTenantId)
        if (tenant) {
            setSlug(tenant.slug)
            setName(tenant.name)
            setStatus(tenant.status)
            setSettings(JSON.stringify(tenant.settings, null, 2))
        }
    }, [selectedTenantId, tenants])

    const handleCreate = async () => {
        setIsSubmitting(true)
        try {
            await api.post("/api/v1/tenants", {
                slug,
                name,
                settings: parseJsonObject(settings, "Tenant settings"),
            })
            toast.success("Tenant created")
            setSlug("")
            setName("")
            setSettings(DEFAULT_SETTINGS)
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create tenant"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const handleUpdate = async () => {
        if (!selectedTenantId) {
            return
        }

        setIsSubmitting(true)
        try {
            await api.put(`/api/v1/tenants/${selectedTenantId}`, {
                slug,
                name,
                settings: parseJsonObject(settings, "Tenant settings"),
            })
            toast.success("Tenant updated")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to update tenant"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const handleStatus = async () => {
        if (!selectedTenantId) {
            return
        }

        setIsSubmitting(true)
        try {
            await api.post(`/api/v1/tenants/${selectedTenantId}/status`, {
                status,
            })
            toast.success("Tenant status updated")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to update tenant status"))
        } finally {
            setIsSubmitting(false)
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
            <motion.div variants={itemVariants} className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="text-4xl font-extrabold tracking-tight text-gradient">Tenants</h1>
                    <p className="text-muted-foreground mt-2">Create, edit and change tenant status through the backend multi-tenant API.</p>
                </div>
                <Button variant="outline" onClick={refresh} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 md:grid-cols-4">
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Total Tenants</CardDescription>
                        <CardTitle>{tenants.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Active</CardDescription>
                        <CardTitle>{tenants.filter((tenant) => tenant.status === "active").length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Suspended</CardDescription>
                        <CardTitle>{tenants.filter((tenant) => tenant.status === "suspended").length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Archived</CardDescription>
                        <CardTitle>{tenants.filter((tenant) => tenant.status === "archived").length}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[1.05fr_0.95fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Create Tenant</CardTitle>
                        <CardDescription>Administrators can provision a new tenant and its initial settings.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-5">
                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Slug" value={slug} onChange={(event) => setSlug(event.target.value)} />
                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Name" value={name} onChange={(event) => setName(event.target.value)} />
                        <Textarea className="bg-black/20 backdrop-blur-md rounded-xl border-white/5 resize-none" rows={8} value={settings} onChange={(event) => setSettings(event.target.value)} />
                        <Button onClick={handleCreate} disabled={isSubmitting || !slug.trim() || !name.trim()}>
                            <Building2 className="mr-2 h-4 w-4" />
                            Create Tenant
                        </Button>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Manage Tenant</CardTitle>
                        <CardDescription>Select an existing tenant to edit its metadata and lifecycle status.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-5">
                        <div className="grid gap-2">
                            <Label htmlFor="tenant-select" className="text-muted-foreground">Select Tenant</Label>
                            <select
                                id="tenant-select"
                                className="border-input bg-black/20 backdrop-blur-md h-11 rounded-xl border-white/5 px-3 text-sm focus:ring-2 focus:ring-primary focus:outline-none transition-all duration-300 w-full"
                                value={selectedTenantId}
                                onChange={(event) => setSelectedTenantId(event.target.value)}
                            >
                                <option value="">Select a tenant</option>
                                {tenants.map((tenant) => (
                                    <option key={tenant.id} value={tenant.id}>
                                        {tenant.slug} - {tenant.name}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Slug" value={slug} onChange={(event) => setSlug(event.target.value)} />
                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Name" value={name} onChange={(event) => setName(event.target.value)} />
                        <Textarea className="bg-black/20 backdrop-blur-md rounded-xl border-white/5 resize-none" rows={8} value={settings} onChange={(event) => setSettings(event.target.value)} />
                        <div className="grid gap-2 mt-2">
                            <Label htmlFor="tenant-status" className="text-muted-foreground">Status</Label>
                            <select
                                id="tenant-status"
                                className="border-input bg-black/20 backdrop-blur-md h-11 rounded-xl border-white/5 px-3 text-sm focus:ring-2 focus:ring-primary focus:outline-none transition-all duration-300 w-full"
                                value={status}
                                onChange={(event) => setStatus(event.target.value as TenantInfo["status"])}
                            >
                                <option value="active">active</option>
                                <option value="suspended">suspended</option>
                                <option value="archived">archived</option>
                            </select>
                        </div>
                        <div className="flex gap-2">
                            <Button variant="outline" onClick={handleUpdate} disabled={isSubmitting || !selectedTenantId}>
                                Update Tenant
                            </Button>
                            <Button variant="outline" onClick={handleStatus} disabled={isSubmitting || !selectedTenantId}>
                                Apply Status
                            </Button>
                        </div>
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card>
                    <CardHeader>
                        <CardTitle>Tenant Directory</CardTitle>
                        <CardDescription>Current tenants returned by `/api/v1/tenants`.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {tenants.length === 0 ? (
                            <div className="text-sm text-muted-foreground">No tenants available.</div>
                        ) : (
                            tenants.map((tenant) => (
                                <div key={tenant.id} className="rounded-lg border p-4">
                                    <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
                                        <div className="space-y-2">
                                            <div className="font-medium">{tenant.name}</div>
                                            <div className="text-xs text-muted-foreground">{tenant.slug}</div>
                                            <div className="text-xs text-muted-foreground break-all">{tenant.id}</div>
                                        </div>
                                        <div className="flex flex-wrap gap-2">
                                            <Badge variant={tenant.status === "active" ? "default" : "secondary"}>{tenant.status}</Badge>
                                            <Badge variant="outline">{new Date(tenant.created_at).toLocaleDateString()}</Badge>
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
