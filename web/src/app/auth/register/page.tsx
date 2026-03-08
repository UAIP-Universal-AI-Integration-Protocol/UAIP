"use client"

import { useState } from "react"
import { useRouter } from "next/navigation"
import Link from "next/link"
import { useForm } from "react-hook-form"
import { zodResolver } from "@hookform/resolvers/zod"
import * as z from "zod"
import { Loader2, Wand2, Globe2, ArrowRight } from "lucide-react"
import { motion, type Variants } from "framer-motion"

import { Button } from "@/components/ui/button"
import {
    Form,
    FormControl,
    FormField,
    FormItem,
    FormLabel,
    FormMessage,
} from "@/components/ui/form"
import { Input } from "@/components/ui/input"
import { toast } from "sonner"
import api, { getApiErrorMessage } from "@/lib/api"
import { useAuthStore } from "@/lib/store"

type RegisterResponse = {
    access_token?: string
}

const formSchema = z.object({
    name: z.string().min(2, "Name must be at least 2 characters"),
    email: z.string().email("Invalid email address"),
    password: z.string()
        .min(12, "Password must be at least 12 characters")
        .regex(/[A-Z]/, "Must contain an uppercase letter")
        .regex(/[a-z]/, "Must contain a lowercase letter")
        .regex(/[0-9]/, "Must contain a number")
        .regex(/[^A-Za-z0-9]/, "Must contain a special character"),
    confirmPassword: z.string()
}).refine((data) => data.password === data.confirmPassword, {
    message: "Passwords do not match",
    path: ["confirmPassword"],
})

export default function RegisterPage() {
    const router = useRouter()
    const [isLoading, setIsLoading] = useState(false)

    const form = useForm<z.infer<typeof formSchema>>({
        resolver: zodResolver(formSchema),
        defaultValues: {
            name: "",
            email: "",
            password: "",
            confirmPassword: "",
        },
    })

    const generatePassword = () => {
        const length = 16
        const charset = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*"
        let retVal = ""
        for (let i = 0, n = charset.length; i < length; ++i) {
            retVal += charset.charAt(Math.floor(Math.random() * n))
        }
        form.setValue("password", retVal)
        form.setValue("confirmPassword", retVal)
        form.trigger("password")
        toast.info("Secure password generated")
    }

    async function onSubmit(values: z.infer<typeof formSchema>) {
        setIsLoading(true)
        try {
            const response = await api.post<RegisterResponse>("/api/v1/auth/register", {
                name: values.name,
                email: values.email,
                password: values.password
            })

            const { access_token } = response.data
            if (access_token) {
                useAuthStore.getState().login(access_token, {
                    id: 'new-user',
                    email: values.email,
                    role: 'viewer'
                })

                toast.success("Account created successfully!")
                router.push("/dashboard")
            } else {
                toast.success("Account created. Please login.")
                router.push("/auth/login")
            }
        } catch (error: unknown) {
            console.error(error)
            toast.error(getApiErrorMessage(error, "Failed to create account"))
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
            {/* Left Side: Showcase */}
            <div className="hidden bg-zinc-950 lg:block relative overflow-hidden border-r border-white/5 order-2 lg:order-1">
                <div className="absolute inset-0">
                    <div className="absolute top-1/4 left-[-10%] w-[600px] h-[600px] bg-blue-500/20 rounded-full blur-[120px] opacity-40 animate-pulse delay-1000"></div>
                    <div className="absolute bottom-[-10%] right-[-10%] w-[600px] h-[600px] bg-purple-500/20 rounded-full blur-[100px] opacity-40"></div>
                </div>

                <div className="absolute inset-0 bg-[linear-gradient(to_right,#ffffff08_1px,transparent_1px),linear-gradient(to_bottom,#ffffff08_1px,transparent_1px)] bg-[size:32px_32px]"></div>

                <div className="relative h-full flex flex-col justify-between p-12 text-white z-10">
                    <div className="flex items-center gap-3 text-xl font-bold tracking-tight">
                        <div className="p-2 bg-gradient-to-br from-primary to-purple-600 rounded-xl">
                            <Globe2 className="h-6 w-6 text-white" />
                        </div>
                        UAIP Hub
                    </div>

                    <motion.div
                        initial={{ opacity: 0, x: -20 }}
                        animate={{ opacity: 1, x: 0 }}
                        transition={{ duration: 0.8, ease: "easeOut" }}
                        className="max-w-md"
                    >
                        <blockquote className="space-y-6">
                            <p className="text-3xl font-medium leading-tight text-white/90">
                                "Join the future of Universal AI Integration.
                                Build, Deploy, and Manage your AI Agents with an unparalleled developer experience."
                            </p>
                            <footer className="text-zinc-400 font-medium flex items-center gap-3">
                                <div className="h-px w-8 bg-zinc-600"></div>
                                Welcome to the hub
                            </footer>
                        </blockquote>
                    </motion.div>
                </div>
            </div>

            {/* Right Side: Form */}
            <div className="flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8 relative z-10 order-1 lg:order-2">
                <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[500px] h-[500px] bg-primary/10 rounded-full blur-[100px] opacity-30 pointer-events-none"></div>

                <motion.div
                    variants={containerVariants}
                    initial="hidden"
                    animate="show"
                    className="mx-auto grid w-full max-w-[450px] gap-8 bg-black/40 backdrop-blur-2xl p-8 sm:p-10 rounded-3xl border border-white/10 shadow-2xl relative"
                >
                    <motion.div variants={itemVariants} className="flex flex-col space-y-2 text-center">
                        <h1 className="text-3xl font-bold tracking-tight text-white">
                            Create an account
                        </h1>
                        <p className="text-sm text-zinc-400">
                            Enter your details below to get started with UAIP
                        </p>
                    </motion.div>

                    <motion.div variants={itemVariants}>
                        <Form {...form}>
                            <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-5">
                                <FormField
                                    control={form.control}
                                    name="name"
                                    render={({ field }) => (
                                        <FormItem>
                                            <FormLabel className="text-zinc-300">Full Name</FormLabel>
                                            <FormControl>
                                                <Input
                                                    placeholder="John Doe"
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
                                    name="email"
                                    render={({ field }) => (
                                        <FormItem>
                                            <FormLabel className="text-zinc-300">Email Address</FormLabel>
                                            <FormControl>
                                                <Input
                                                    placeholder="name@example.com"
                                                    type="email"
                                                    className="bg-black/50 border-white/10 focus-visible:ring-primary/50 focus-visible:border-primary/50 h-12 rounded-xl transition-all"
                                                    {...field}
                                                />
                                            </FormControl>
                                            <FormMessage className="text-red-400" />
                                        </FormItem>
                                    )}
                                />
                                <div className="grid gap-5">
                                    <FormField
                                        control={form.control}
                                        name="password"
                                        render={({ field }) => (
                                            <FormItem>
                                                <FormLabel className="text-zinc-300">Password</FormLabel>
                                                <div className="flex gap-2">
                                                    <FormControl>
                                                        <Input
                                                            placeholder="••••••••"
                                                            type="password"
                                                            className="bg-black/50 border-white/10 focus-visible:ring-primary/50 focus-visible:border-primary/50 h-12 rounded-xl transition-all font-mono text-lg"
                                                            {...field}
                                                        />
                                                    </FormControl>
                                                    <Button
                                                        type="button"
                                                        variant="outline"
                                                        onClick={generatePassword}
                                                        title="Generate Secure Password"
                                                        className="h-12 w-12 rounded-xl border-white/10 bg-black/40 hover:bg-white/10 shrink-0"
                                                    >
                                                        <Wand2 className="h-5 w-5 text-primary" />
                                                    </Button>
                                                </div>
                                                <FormMessage className="text-red-400 text-xs" />
                                            </FormItem>
                                        )}
                                    />
                                    <FormField
                                        control={form.control}
                                        name="confirmPassword"
                                        render={({ field }) => (
                                            <FormItem>
                                                <FormLabel className="text-zinc-300">Confirm Password</FormLabel>
                                                <FormControl>
                                                    <Input
                                                        placeholder="••••••••"
                                                        type="password"
                                                        className="bg-black/50 border-white/10 focus-visible:ring-primary/50 focus-visible:border-primary/50 h-12 rounded-xl transition-all font-mono text-lg"
                                                        {...field}
                                                    />
                                                </FormControl>
                                                <FormMessage className="text-red-400" />
                                            </FormItem>
                                        )}
                                    />
                                </div>
                                <Button
                                    type="submit"
                                    className="w-full h-12 mt-2 rounded-xl bg-primary hover:bg-primary/90 text-primary-foreground shadow-lg shadow-primary/25 transition-all group"
                                    disabled={isLoading}
                                >
                                    {isLoading ? (
                                        <>
                                            <Loader2 className="mr-2 h-5 w-5 animate-spin" />
                                            Creating...
                                        </>
                                    ) : (
                                        <>
                                            Create Account
                                            <ArrowRight className="ml-2 h-4 w-4 opacity-70 group-hover:translate-x-1 transition-transform" />
                                        </>
                                    )}
                                </Button>
                            </form>
                        </Form>
                    </motion.div>

                    <motion.div variants={itemVariants} className="text-center text-sm text-zinc-400">
                        Already have an account?{" "}
                        <Link
                            href="/auth/login"
                            className="font-medium text-primary hover:text-primary/80 transition-colors underline-offset-4 hover:underline"
                        >
                            Sign In
                        </Link>
                    </motion.div>
                </motion.div>
            </div>
        </div>
    )
}
