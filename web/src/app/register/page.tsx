"use client";

import Link from "next/link";
import { Button } from "@/components/ui/button";
import { ArrowRight, Lock, Mail, User, ShieldAlert } from "lucide-react";
import { useState } from "react";

export default function RegisterPage() {
    const [password, setPassword] = useState("");
    const [confirmPassword, setConfirmPassword] = useState("");
    const [error, setError] = useState("");

    const handlePasswordChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        setPassword(e.target.value);
        if (confirmPassword && e.target.value !== confirmPassword) {
            setError("Passwords do not match");
        } else {
            setError("");
        }
    };

    const handleConfirmChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        setConfirmPassword(e.target.value);
        if (password && e.target.value !== password) {
            setError("Passwords do not match");
        } else {
            setError("");
        }
    };

    return (
        <div className="min-h-screen flex items-center justify-center p-4 bg-background relative overflow-hidden">
            {/* Background Orbs */}
            <div className="absolute top-[10%] left-[-5%] w-[600px] h-[600px] bg-emerald-500/10 blur-[120px] rounded-full pointer-events-none" />
            <div className="absolute bottom-[-10%] right-[-5%] w-[500px] h-[500px] bg-cyan-500/10 blur-[100px] rounded-full pointer-events-none" />

            <div className="w-full max-w-md animate-reveal z-10">
                <div className="text-center mb-8">
                    <div className="inline-flex items-center justify-center w-12 h-12 rounded-2xl bg-gradient-to-tr from-cyan-500 to-emerald-500 mb-4 shadow-lg shadow-cyan-500/20">
                        <span className="text-white font-bold text-xl">U</span>
                    </div>
                    <h1 className="text-3xl font-extrabold tracking-tight text-foreground">Create your Hub</h1>
                    <p className="text-muted-foreground mt-2">Get started free with UAIP</p>
                </div>

                <div className="glass-card p-8 rounded-3xl shadow-xl border border-border/50">
                    <form className="space-y-4">
                        <div className="space-y-2">
                            <label className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Full Name</label>
                            <div className="relative">
                                <div className="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none">
                                    <User className="h-5 w-5 text-muted-foreground" />
                                </div>
                                <input
                                    type="text"
                                    className="w-full bg-black/5 dark:bg-white/5 border border-border/50 rounded-xl pl-10 pr-4 py-3 text-sm focus:outline-none focus:ring-2 focus:ring-cyan-500/50 text-foreground transition-all"
                                    placeholder="John Doe"
                                    required
                                />
                            </div>
                        </div>

                        <div className="space-y-2">
                            <label className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Email Address</label>
                            <div className="relative">
                                <div className="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none">
                                    <Mail className="h-5 w-5 text-muted-foreground" />
                                </div>
                                <input
                                    type="email"
                                    className="w-full bg-black/5 dark:bg-white/5 border border-border/50 rounded-xl pl-10 pr-4 py-3 text-sm focus:outline-none focus:ring-2 focus:ring-cyan-500/50 text-foreground transition-all"
                                    placeholder="name@example.com"
                                    required
                                />
                            </div>
                        </div>

                        <div className="space-y-2">
                            <label className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Password</label>
                            <div className="relative">
                                <div className="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none">
                                    <Lock className="h-5 w-5 text-muted-foreground" />
                                </div>
                                <input
                                    type="password"
                                    value={password}
                                    onChange={handlePasswordChange}
                                    className={`w-full bg-black/5 dark:bg-white/5 border ${error ? 'border-red-500/50 focus:ring-red-500/50' : 'border-border/50 focus:ring-cyan-500/50'} rounded-xl pl-10 pr-4 py-3 text-sm focus:outline-none focus:ring-2 text-foreground transition-all`}
                                    placeholder="Create a strong password"
                                    required
                                />
                            </div>
                        </div>

                        <div className="space-y-2">
                            <label className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Confirm Password</label>
                            <div className="relative">
                                <div className="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none">
                                    <Lock className="h-5 w-5 text-muted-foreground" />
                                </div>
                                <input
                                    type="password"
                                    value={confirmPassword}
                                    onChange={handleConfirmChange}
                                    className={`w-full bg-black/5 dark:bg-white/5 border ${error ? 'border-red-500/50 focus:ring-red-500/50' : 'border-border/50 focus:ring-cyan-500/50'} rounded-xl pl-10 pr-4 py-3 text-sm focus:outline-none focus:ring-2 text-foreground transition-all`}
                                    placeholder="Confirm your password"
                                    required
                                />
                            </div>
                        </div>

                        {error && (
                            <div className="flex items-center gap-2 p-3 text-sm text-red-500 bg-red-500/10 border border-red-500/20 rounded-xl animate-reveal">
                                <ShieldAlert className="w-4 h-4 shrink-0" />
                                <p className="font-medium">{error}</p>
                            </div>
                        )}

                        <Button className="w-full py-6 rounded-xl text-base font-semibold group mt-4 bg-cyan-600 hover:bg-cyan-500 text-white shadow-lg shadow-cyan-500/25 hover:shadow-cyan-500/40 transition-all">
                            Initialize Account
                            <ArrowRight className="ml-2 h-4 w-4 group-hover:translate-x-1 transition-transform" />
                        </Button>
                    </form>

                    <div className="mt-8 text-center">
                        <p className="text-sm text-muted-foreground">
                            Already have a Hub?{" "}
                            <Link href="/login" className="font-semibold text-foreground hover:text-cyan-500 transition-colors">
                                Sign in instead
                            </Link>
                        </p>
                    </div>
                </div>
            </div>
        </div>
    );
}
