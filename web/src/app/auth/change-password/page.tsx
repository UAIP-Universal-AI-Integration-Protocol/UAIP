"use client"

import { useState } from "react"
import { useRouter } from "next/navigation"
import { useForm } from "react-hook-form"
import { zodResolver } from "@hookform/resolvers/zod"
import * as z from "zod"
import { Loader2, ShieldCheck, LockKeyhole, ArrowRight, ShieldAlert } from "lucide-react"
import { motion, type Variants } from "framer-motion"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import {
    Form,
    FormControl,
    FormField,
    FormItem,
    FormLabel,
    FormMessage,
} from "@/components/ui/form"
import { toast } from "sonner"
import api, { getApiErrorMessage } from "@/lib/api"
import { useAuthStore } from "@/lib/store"

const formSchema = z.object({
    currentPassword: z.string().min(1, "Current password is required"),
    newPassword: z.string()
        .min(12, "Password must be at least 12 characters")
        .regex(/[A-Z]/, "Must contain an uppercase letter")
        .regex(/[a-z]/, "Must contain a lowercase letter")
        .regex(/[0-9]/, "Must contain a number")
        .regex(/[^A-Za-z0-9]/, "Must contain a special character"),
    confirmPassword: z.string(),
}).refine((data) => data.newPassword === data.confirmPassword, {
    message: "Passwords do not match",
    path: ["confirmPassword"],
})

export default function ChangePasswordPage() {
    const router = useRouter()
    const [isLoading, setIsLoading] = useState(false)
    const token = useAuthStore((state) => state.token)

    const form = useForm<z.infer<typeof formSchema>>({
        resolver: zodResolver(formSchema),
        defaultValues: {
            currentPassword: "",
            newPassword: "",
            confirmPassword: "",
        },
    })

    async function onSubmit(values: z.infer<typeof formSchema>) {
        if (!token) {
            toast.error("Session expired. Please login again.")
            router.push("/auth/login")
            return
        }

        setIsLoading(true)
        try {
            await api.post("/api/v1/auth/change-password", {
                current_password: values.currentPassword,
                new_password: values.newPassword
            })

            toast.success("Password changed successfully", {
                description: "You can now continue to the dashboard.",
            })

            router.push("/dashboard")
        } catch (error: unknown) {
            console.error(error)
            toast.error(getApiErrorMessage(error, "Failed to change password"))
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
                <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[500px] h-[500px] bg-emerald-500/20 rounded-full blur-[100px] opacity-20 pointer-events-none"></div>

                <motion.div
                    variants={containerVariants}
                    initial="hidden"
                    animate="show"
                    className="mx-auto grid w-full max-w-[450px] gap-8 bg-black/40 backdrop-blur-2xl p-8 sm:p-10 rounded-3xl border border-white/10 shadow-2xl relative"
                >
                    <motion.div variants={itemVariants} className="flex flex-col space-y-2 text-center">
                        <div className="mx-auto bg-emerald-500/10 p-4 rounded-2xl mb-4 border border-emerald-500/20 shadow-lg shadow-emerald-500/10">
                            <LockKeyhole className="h-8 w-8 text-emerald-400" />
                        </div>
                        <h1 className="text-3xl font-bold tracking-tight text-white">
                            Change Password
                        </h1>
                        <p className="text-sm text-zinc-400 max-w-sm mx-auto">
                            For your security, please update your password before continuing to your workspace.
                        </p>
                    </motion.div>

                    <motion.div variants={itemVariants}>
                        <Form {...form}>
                            <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-5">
                                <FormField
                                    control={form.control}
                                    name="currentPassword"
                                    render={({ field }) => (
                                        <FormItem>
                                            <FormLabel className="text-zinc-300">Current Password</FormLabel>
                                            <FormControl>
                                                <Input
                                                    type="password"
                                                    placeholder="••••••••"
                                                    className="bg-black/50 border-white/10 focus-visible:ring-emerald-500/50 focus-visible:border-emerald-500/50 h-12 rounded-xl transition-all"
                                                    {...field}
                                                />
                                            </FormControl>
                                            <FormMessage className="text-red-400" />
                                        </FormItem>
                                    )}
                                />
                                <FormField
                                    control={form.control}
                                    name="newPassword"
                                    render={({ field }) => (
                                        <FormItem>
                                            <FormLabel className="text-zinc-300">New Password</FormLabel>
                                            <FormControl>
                                                <Input
                                                    type="password"
                                                    placeholder="••••••••"
                                                    className="bg-black/50 border-white/10 focus-visible:ring-emerald-500/50 focus-visible:border-emerald-500/50 h-12 rounded-xl transition-all font-mono"
                                                    {...field}
                                                />
                                            </FormControl>
                                            <FormMessage className="text-red-400 text-xs" />
                                        </FormItem>
                                    )}
                                />
                                <FormField
                                    control={form.control}
                                    name="confirmPassword"
                                    render={({ field }) => (
                                        <FormItem>
                                            <FormLabel className="text-zinc-300">Confirm New Password</FormLabel>
                                            <FormControl>
                                                <Input
                                                    type="password"
                                                    placeholder="••••••••"
                                                    className="bg-black/50 border-white/10 focus-visible:ring-emerald-500/50 focus-visible:border-emerald-500/50 h-12 rounded-xl transition-all font-mono"
                                                    {...field}
                                                />
                                            </FormControl>
                                            <FormMessage className="text-red-400" />
                                        </FormItem>
                                    )}
                                />
                                <Button
                                    type="submit"
                                    className="w-full h-12 mt-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white shadow-lg shadow-emerald-600/25 transition-all group"
                                    disabled={isLoading}
                                >
                                    {isLoading ? (
                                        <Loader2 className="mr-2 h-5 w-5 animate-spin" />
                                    ) : (
                                        <>
                                            Update Password
                                            <ArrowRight className="ml-2 h-4 w-4 opacity-70 group-hover:translate-x-1 transition-transform" />
                                        </>
                                    )}
                                </Button>
                            </form>
                        </Form>
                    </motion.div>
                </motion.div>
            </div>

            {/* Right Side: Security Context */}
            <div className="hidden bg-zinc-950 lg:block relative overflow-hidden border-l border-white/5">
                <div className="absolute inset-0">
                    <div className="absolute top-[10%] right-[-10%] w-[800px] h-[800px] bg-emerald-500/10 rounded-full blur-[120px]"></div>
                </div>

                <div className="absolute inset-0 bg-[linear-gradient(to_right,#ffffff08_1px,transparent_1px),linear-gradient(to_bottom,#ffffff08_1px,transparent_1px)] bg-[size:32px_32px]"></div>

                <div className="relative h-full flex flex-col items-center justify-center p-12 text-white z-10">
                    <motion.div
                        initial={{ opacity: 0, scale: 0.95 }}
                        animate={{ opacity: 1, scale: 1 }}
                        transition={{ duration: 0.8 }}
                        className="flex flex-col items-center max-w-md text-center"
                    >
                        <ShieldAlert className="h-24 w-24 text-emerald-400 mb-8 opacity-90" />
                        <h2 className="text-3xl font-bold mb-6 text-white tracking-tight">
                            Identity Protection
                        </h2>
                        <blockquote className="space-y-4">
                            <p className="text-lg text-zinc-400 leading-relaxed font-light">
                                "Security is not an add-on; it involves every layer of our integration protocol. We enforce strong credentials to maintain a Zero Trust environment."
                            </p>
                        </blockquote>

                        <div className="mt-12 bg-black/40 backdrop-blur-xl p-6 rounded-2xl border border-white/5 text-left w-full">
                            <h3 className="text-sm font-semibold text-emerald-400 uppercase tracking-widest mb-4">Password Requirements</h3>
                            <ul className="text-sm text-zinc-400 space-y-3">
                                <li className="flex items-center gap-3">
                                    <div className="h-1.5 w-1.5 rounded-full bg-emerald-500"></div> Minimum 12 characters
                                </li>
                                <li className="flex items-center gap-3">
                                    <div className="h-1.5 w-1.5 rounded-full bg-emerald-500"></div> Uppercase & lowercase letters
                                </li>
                                <li className="flex items-center gap-3">
                                    <div className="h-1.5 w-1.5 rounded-full bg-emerald-500"></div> Numbers & special characters
                                </li>
                            </ul>
                        </div>
                    </motion.div>
                </div>
            </div>
        </div>
    )
}
