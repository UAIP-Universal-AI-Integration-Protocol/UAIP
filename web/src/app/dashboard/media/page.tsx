"use client"

import { useEffect, useState } from "react"
import { motion, type Variants } from "framer-motion"
import { Film, Play, RefreshCw, Trash2, Upload } from "lucide-react"

import api, { getApiErrorMessage } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "sonner"
import type {
    MediaItem,
    MediaListResponse,
    MediaType,
    StreamQuality,
    StreamSessionResponse,
} from "@/types/api"

function formatBytes(value: number) {
    if (value < 1024) return `${value} B`
    if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KB`
    if (value < 1024 * 1024 * 1024) return `${(value / (1024 * 1024)).toFixed(1)} MB`
    return `${(value / (1024 * 1024 * 1024)).toFixed(1)} GB`
}

export default function MediaPage() {
    const [media, setMedia] = useState<MediaItem[]>([])
    const [streams, setStreams] = useState<StreamSessionResponse[]>([])
    const [isLoading, setIsLoading] = useState(true)
    const [isSubmitting, setIsSubmitting] = useState(false)

    const [filename, setFilename] = useState("")
    const [mediaType, setMediaType] = useState<MediaType>("video")
    const [format, setFormat] = useState("mp4")
    const [mimeType, setMimeType] = useState("video/mp4")
    const [sizeBytes, setSizeBytes] = useState("1048576")
    const [storagePath, setStoragePath] = useState("/media/demo.mp4")
    const [assetUrl, setAssetUrl] = useState("")
    const [tags, setTags] = useState("demo,frontend")
    const [streamQuality, setStreamQuality] = useState<StreamQuality>("auto")

    const refresh = async () => {
        setIsLoading(true)
        try {
            const response = await api.get<MediaListResponse>("/api/v1/media")
            setMedia(response.data.media_files)
        } catch (error) {
            setMedia([])
            toast.error(getApiErrorMessage(error, "Failed to load media"))
        } finally {
            setIsLoading(false)
        }
    }

    useEffect(() => {
        refresh()
    }, [])

    const handleCreate = async () => {
        setIsSubmitting(true)
        try {
            await api.post("/api/v1/media/upload", {
                filename,
                media_type: mediaType,
                format,
                mime_type: mimeType,
                size_bytes: Number(sizeBytes),
                storage_path: storagePath,
                url: assetUrl || undefined,
                tags: tags.split(",").map((tag) => tag.trim()).filter(Boolean),
            })
            toast.success("Media asset registered")
            setFilename("")
            setAssetUrl("")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to register media"))
        } finally {
            setIsSubmitting(false)
        }
    }

    const handleDelete = async (item: MediaItem) => {
        try {
            await api.delete(`/api/v1/media/${item.id}`)
            toast.success("Media deleted")
            await refresh()
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to delete media"))
        }
    }

    const handleStartStream = async (item: MediaItem) => {
        try {
            const response = await api.post<StreamSessionResponse>("/api/v1/streaming/sessions", {
                media_id: item.id,
                protocol: "HLS",
                quality: streamQuality,
                adaptive: true,
                is_live: false,
            })
            setStreams((current) => [response.data, ...current.filter((stream) => stream.id !== response.data.id)])
            toast.success("Streaming session created")
        } catch (error) {
            toast.error(getApiErrorMessage(error, "Failed to create stream session"))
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
            <motion.div variants={itemVariants} className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
                <div>
                    <h1 className="text-4xl font-extrabold tracking-tight mb-2 text-gradient">Media Library</h1>
                    <p className="text-muted-foreground mt-2">
                        Register media assets and create streaming sessions through the backend media API.
                    </p>
                </div>
                <Button variant="outline" onClick={refresh} disabled={isLoading}>
                    <RefreshCw className="mr-2 h-4 w-4" />
                    Refresh
                </Button>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-4 md:grid-cols-4">
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Assets</CardDescription>
                        <CardTitle>{media.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Streams Tracked</CardDescription>
                        <CardTitle>{streams.length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Videos</CardDescription>
                        <CardTitle>{media.filter((item) => item.media_type.toLowerCase() === "video").length}</CardTitle>
                    </CardHeader>
                </Card>
                <Card className="h-full">
                    <CardHeader className="pb-2">
                        <CardDescription>Pending</CardDescription>
                        <CardTitle>{media.filter((item) => item.status === "pending").length}</CardTitle>
                    </CardHeader>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants} className="grid gap-6 xl:grid-cols-[0.95fr_1.05fr]">
                <Card>
                    <CardHeader>
                        <CardTitle>Register Media Asset</CardTitle>
                        <CardDescription>
                            The backend currently expects metadata upload, not binary file transfer.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Filename" value={filename} onChange={(event) => setFilename(event.target.value)} />
                        <div className="grid gap-4 md:grid-cols-2">
                            <div className="grid gap-2">
                                <Label htmlFor="media-type" className="text-muted-foreground">Media type</Label>
                                <select
                                    id="media-type"
                                    className="bg-black/20 backdrop-blur-md rounded-xl h-11 border border-white/5 px-3 text-sm text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-primary"
                                    value={mediaType}
                                    onChange={(event) => setMediaType(event.target.value as MediaType)}
                                >
                                    <option value="video" className="bg-background">video</option>
                                    <option value="audio" className="bg-background">audio</option>
                                    <option value="image" className="bg-background">image</option>
                                    <option value="document" className="bg-background">document</option>
                                </select>
                            </div>
                            <div className="grid gap-2">
                                <Label htmlFor="media-quality" className="text-muted-foreground">Stream quality</Label>
                                <select
                                    id="media-quality"
                                    className="bg-black/20 backdrop-blur-md rounded-xl h-11 border border-white/5 px-3 text-sm text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-primary"
                                    value={streamQuality}
                                    onChange={(event) => setStreamQuality(event.target.value as StreamQuality)}
                                >
                                    <option value="auto" className="bg-background">auto</option>
                                    <option value="low" className="bg-background">low</option>
                                    <option value="medium" className="bg-background">medium</option>
                                    <option value="high" className="bg-background">high</option>
                                    <option value="fullhd" className="bg-background">fullhd</option>
                                    <option value="ultrahd" className="bg-background">ultrahd</option>
                                </select>
                            </div>
                        </div>
                        <div className="grid gap-4 md:grid-cols-3">
                            <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Format" value={format} onChange={(event) => setFormat(event.target.value)} />
                            <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="MIME type" value={mimeType} onChange={(event) => setMimeType(event.target.value)} />
                            <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Size bytes" value={sizeBytes} onChange={(event) => setSizeBytes(event.target.value)} />
                        </div>
                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Storage path" value={storagePath} onChange={(event) => setStoragePath(event.target.value)} />
                        <Input className="bg-black/20 backdrop-blur-md rounded-xl h-11 border-white/5" placeholder="Source URL (optional)" value={assetUrl} onChange={(event) => setAssetUrl(event.target.value)} />
                        <Textarea className="bg-black/20 backdrop-blur-md rounded-xl border border-white/5 resize-none" rows={3} value={tags} onChange={(event) => setTags(event.target.value)} />
                        <Button onClick={handleCreate} disabled={isSubmitting || !filename.trim()}>
                            <Upload className="mr-2 h-4 w-4" />
                            Register Asset
                        </Button>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Asset Catalog</CardTitle>
                        <CardDescription>Media returned by `/api/v1/media`.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {media.length === 0 ? (
                            <div className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">
                                No media assets available.
                            </div>
                        ) : (
                            media.map((item) => (
                                <div key={item.id} className="rounded-lg border p-4">
                                    <div className="flex flex-col gap-4 md:flex-row md:items-start md:justify-between">
                                        <div className="space-y-2">
                                            <div className="flex items-center gap-2">
                                                <Film className="h-4 w-4" />
                                                <div className="font-medium">{item.filename}</div>
                                            </div>
                                            <div className="flex flex-wrap gap-2">
                                                <Badge variant="secondary">{item.media_type}</Badge>
                                                <Badge variant="secondary">{item.status}</Badge>
                                                <Badge variant="outline">{item.format}</Badge>
                                            </div>
                                            <div className="text-xs text-muted-foreground break-all">{item.storage_path}</div>
                                            <div className="text-xs text-muted-foreground">
                                                {formatBytes(item.size_bytes)} - Uploaded {new Date(item.uploaded_at).toLocaleString()}
                                            </div>
                                        </div>
                                        <div className="flex gap-2">
                                            <Button variant="outline" onClick={() => handleStartStream(item)}>
                                                <Play className="mr-2 h-4 w-4" />
                                                Stream
                                            </Button>
                                            <Button variant="outline" onClick={() => handleDelete(item)}>
                                                <Trash2 className="mr-2 h-4 w-4" />
                                                Delete
                                            </Button>
                                        </div>
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </motion.div>

            <motion.div variants={itemVariants}>
                <Card>
                    <CardHeader>
                        <CardTitle>Recent Stream Sessions</CardTitle>
                        <CardDescription>Sessions created from this dashboard.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4">
                        {streams.length === 0 ? (
                            <div className="text-sm text-muted-foreground">No stream sessions created yet.</div>
                        ) : (
                            streams.map((stream) => (
                                <div key={stream.id} className="rounded-lg border p-4 text-sm">
                                    <div className="flex flex-col gap-2 md:flex-row md:items-center md:justify-between">
                                        <div>
                                            <div className="font-medium break-all">{stream.id}</div>
                                            <div className="text-muted-foreground break-all">Media {stream.media_id}</div>
                                        </div>
                                        <Badge>{stream.state}</Badge>
                                    </div>
                                    <div className="mt-2 text-muted-foreground">
                                        {stream.protocol} - {stream.quality} - Clients {stream.clients_count}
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
