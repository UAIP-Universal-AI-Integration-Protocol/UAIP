"use client"

import { useState } from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { zodResolver } from "@hookform/resolvers/zod"
import { useForm } from "react-hook-form"
import * as z from "zod"
import { Loader2, ShieldCheck, Cpu, ArrowRight } from "lucide-react"
import { motion, type Variants } from "framer-motion"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import api, { getApiErrorMessage } from "@/lib/api"
import { useAuthStore } from "@/lib/store"
import {
    Form,
    FormControl,
    FormField,
    FormItem,
    FormLabel,
    FormMessage,
} from "@/components/ui/form"
import { toast } from "sonner"

type LoginResponse = {
    access_token: string
    require_password_change?: boolean
}

const formSchema = z.object({
    email: z.string().email({
        message: "Please enter a valid email address.",
    }),
    password: z.string().min(8, {
        message: "Password must be at least 8 characters.",
    }),
})

export default function LoginPage() {
    const router = useRouter()
    const [isLoading, setIsLoading] = useState(false)
    const login = useAuthStore((state) => state.login)

    const form = useForm<z.infer<typeof formSchema>>({
        resolver: zodResolver(formSchema),
        defaultValues: {
            email: "",
            password: "",
        },
    })

    async function onSubmit(values: z.infer<typeof formSchema>) {
        setIsLoading(true)

        try {
            const response = await api.post<LoginResponse>('/api/v1/auth/login', {
                grant_type: 'client_credentials',
                client_id: values.email,
                client_secret: values.password
            })

            const { access_token, require_password_change } = response.data

            login(access_token, {
                id: 'current-user',
                email: values.email,
                role: 'admin' // TODO: Get actual role from response
            })

            if (require_password_change) {
                toast.warning("Password Change Required", {
                    description: "For security, you must change your password before proceeding.",
                })
                router.push("/auth/change-password")
                return
            }

            toast.success("Authentication successful", {
                description: "Redirecting to dashboard...",
            })

            router.push("/dashboard")
        } catch (error: unknown) {
            console.error("Login Error:", error)
            toast.error("Authentication failed", {
                description: getApiErrorMessage(error, "Please check your login details.")
            })
        } finally {
            setIsLoading(false)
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
        <div className="w-full lg:grid lg:min-h-screen lg:grid-cols-2 xl:min-h-screen bg-black">
            {/* Left Side: Form */}
            <div className="flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8 relative z-10">
                {/* Subtle ambient glow behind the form */}
                <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[500px] h-[500px] bg-primary/20 rounded-full blur-[100px] opacity-30 pointer-events-none"></div>

                <motion.div
                    variants={containerVariants}
                    initial="hidden"
                    animate="show"
                    className="mx-auto grid w-full max-w-[400px] gap-8 bg-black/40 backdrop-blur-2xl p-8 sm:p-10 rounded-3xl border border-white/10 shadow-2xl relative"
                >
                    <motion.div variants={itemVariants} className="grid gap-2 text-center">
                        <div className="flex justify-center mb-4">
                            <div className="p-4 bg-primary/10 rounded-2xl border border-primary/20 shadow-lg shadow-primary/20">
                                <Cpu className="h-8 w-8 text-primary animate-pulse" />
                            </div>
                        </div>
                        <h1 className="text-3xl font-bold tracking-tight text-white">Welcome back</h1>
                        <p className="text-sm text-zinc-400">
                            Enter your credentials to access the UAIP Hub
                        </p>
                    </motion.div>

                    <motion.div variants={itemVariants}>
                        <Form {...form}>
                            <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-5">
                                <FormField
                                    control={form.control}
                                    name="email"
                                    render={({ field }) => (
                                        <FormItem>
                                            <FormLabel className="text-zinc-300">Email Address</FormLabel>
                                            <FormControl>
                                                <Input
                                                    placeholder="admin@uaip.io"
                                                    className="bg-black/50 border-white/10 focus-visible:ring-primary/50 focus-visible:border-primary/50 h-12 rounded-xl transition-all"
                                                    {...field}
                                                />
                                            </FormControl>
                                            <FormMessage className="text-red-400" />
                                        </FormItem>
                                    )}
                                />
                                <FormField
                                    control={form.control}
                                    name="password"
                                    render={({ field }) => (
                                        <FormItem>
                                            <div className="flex items-center justify-between">
                                                <FormLabel className="text-zinc-300">Password</FormLabel>
                                                <Link href="/auth/forgot-password" className="text-xs text-primary hover:text-primary/80 transition-colors">
                                                    Forgot password?
                                                </Link>
                                            </div>
                                            <div className="relative">
                                                <FormControl>
                                                    <Input
                                                        type="password"
                                                        placeholder="••••••••"
                                                        className="bg-black/50 border-white/10 focus-visible:ring-primary/50 focus-visible:border-primary/50 h-12 rounded-xl transition-all pr-10"
                                                        {...field}
                                                    />
                                                </FormControl>
                                            </div>
                                            <FormMessage className="text-red-400" />
                                        </FormItem>
                                    )}
                                />
                                <Button
                                    type="submit"
                                    className="w-full h-12 rounded-xl bg-primary hover:bg-primary/90 text-primary-foreground shadow-lg shadow-primary/25 transition-all group"
                                    disabled={isLoading}
                                >
                                    {isLoading ? (
                                        <>
                                            <Loader2 className="mr-2 h-5 w-5 animate-spin" />
                                            Authenticating...
                                        </>
                                    ) : (
                                        <>
                                            Sign In
                                            <ArrowRight className="ml-2 h-4 w-4 opacity-70 group-hover:translate-x-1 transition-transform" />
                                        </>
                                    )}
                                </Button>
                            </form>
                        </Form>
                    </motion.div>

                    <motion.div variants={itemVariants} className="text-center text-sm text-zinc-400">
                        Don&apos;t have an account?{" "}
                        <Link href="/auth/register" className="font-medium text-primary hover:text-primary/80 transition-colors underline-offset-4 hover:underline">
                            Create an account
                        </Link>
                    </motion.div>
                </motion.div>
            </div>

            {/* Right Side: Showcase */}
            <div className="hidden bg-zinc-950 lg:block relative overflow-hidden border-l border-white/5">
                {/* Dynamic animated background gradients */}
                <div className="absolute inset-0">
                    <div className="absolute top-[-10%] right-[-5%] w-[800px] h-[800px] bg-primary/20 rounded-full blur-[120px] opacity-40 animate-pulse"></div>
                    <div className="absolute bottom-[-10%] left-[-10%] w-[600px] h-[600px] bg-emerald-500/20 rounded-full blur-[100px] opacity-40"></div>
                </div>

                {/* Grid overlay */}
                <div className="absolute inset-0 bg-[linear-gradient(to_right,#ffffff08_1px,transparent_1px),linear-gradient(to_bottom,#ffffff08_1px,transparent_1px)] bg-[size:32px_32px]"></div>

                <div className="relative h-full flex flex-col items-center justify-center p-12 text-white z-10">
                    <motion.div
                        initial={{ opacity: 0, scale: 0.9 }}
                        animate={{ opacity: 1, scale: 1 }}
                        transition={{ duration: 0.8, ease: "easeOut" }}
                        className="flex flex-col items-center max-w-lg text-center"
                    >
                        <div className="mb-8 relative">
                            <div className="absolute inset-0 bg-emerald-500/30 blur-2xl rounded-full"></div>
                            <ShieldCheck className="h-24 w-24 text-emerald-400 relative z-10 drop-shadow-2xl" />
                        </div>

                        <h2 className="text-4xl lg:text-5xl font-extrabold mb-6 tracking-tight bg-clip-text text-transparent bg-gradient-to-br from-white to-zinc-500">
                            Enterprise Grade Security
                        </h2>

                        <p className="text-lg text-zinc-400 leading-relaxed mb-12">
                            Universal AI Integration Protocol provides military-grade encryption,
                            role-based access control, and complete audit trails for your
                            autonomous AI-driven infrastructure.
                        </p>

                        <div className="grid grid-cols-2 gap-6 w-full">
                            <div className="bg-black/40 backdrop-blur-xl p-6 rounded-2xl border border-white/10 hover:border-primary/50 transition-colors group">
                                <div className="text-4xl font-black text-primary mb-2 group-hover:scale-105 transition-transform origin-left">99.9%</div>
                                <div className="text-sm font-medium text-zinc-400 uppercase tracking-wider">Uptime SLA</div>
                            </div>
                            <div className="bg-black/40 backdrop-blur-xl p-6 rounded-2xl border border-white/10 hover:border-emerald-500/50 transition-colors group">
                                <div className="text-4xl font-black text-emerald-400 mb-2 group-hover:scale-105 transition-transform origin-left">Zero</div>
                                <div className="text-sm font-medium text-zinc-400 uppercase tracking-wider">Trust Architecture</div>
                            </div>
                        </div>
                    </motion.div>
                </div>
            </div>
        </div>
    )
}
