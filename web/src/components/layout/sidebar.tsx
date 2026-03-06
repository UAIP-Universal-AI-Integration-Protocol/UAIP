"use client";

import { motion } from "framer-motion";
import {
    Activity,
    Cpu,
    LayoutDashboard,
    Settings,
    ShieldAlert,
    Terminal,
    Users,
    LogOut,
    ChevronLeft,
    Menu,
    Plug
} from "lucide-react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { cn } from "@/lib/utils";

const navigation = [
    { name: "Dashboard", href: "/dashboard", icon: LayoutDashboard },
    { name: "Devices", href: "/dashboard/devices", icon: Cpu },
    { name: "AI Agents", href: "/dashboard/agents", icon: Terminal },
    { name: "Activity", href: "/dashboard/activity", icon: Activity },
    { name: "Integrations", href: "/dashboard/integrations", icon: Plug },
    { name: "Users", href: "/dashboard/users", icon: Users },
    { name: "Security", href: "/dashboard/security", icon: ShieldAlert },
    { name: "Settings", href: "/dashboard/settings", icon: Settings },
];

export function Sidebar({ isOpen, setIsOpen }: { isOpen: boolean; setIsOpen: (v: boolean) => void }) {
    const pathname = usePathname();

    return (
        <motion.div
            initial={false}
            animate={{ width: isOpen ? "260px" : "80px" }}
            className="relative flex flex-col h-full glass border-r border-border/40 z-20 shrink-0"
        >
            <div className="flex items-center h-16 shrink-0 px-4 mb-4 mt-2 justify-between">
                {isOpen && (
                    <motion.div
                        initial={{ opacity: 0 }}
                        animate={{ opacity: 1 }}
                        className="flex items-center gap-2 pl-2"
                    >
                        <div className="h-8 w-8 rounded-xl bg-gradient-to-tr from-primary to-accent flex items-center justify-center shadow-lg">
                            <span className="text-white font-bold text-sm">U</span>
                        </div>
                        <span className="font-bold text-lg tracking-tight">UAIP Hub</span>
                    </motion.div>
                )}

                <button
                    onClick={() => setIsOpen(!isOpen)}
                    className={cn(
                        "p-2 rounded-xl hover:bg-white/10 dark:hover:bg-white/5 transition-colors text-muted-foreground hover:text-foreground",
                        !isOpen && "mx-auto w-full flex justify-center"
                    )}
                >
                    {isOpen ? <ChevronLeft size={20} /> : <Menu size={20} />}
                </button>
            </div>

            <nav className="flex-1 px-3 space-y-1.5 overflow-y-auto">
                {navigation.map((item) => {
                    const isActive = pathname === item.href;
                    return (
                        <Link
                            key={item.name}
                            href={item.href}
                            className={cn(
                                "flex items-center gap-3 px-3 py-2.5 rounded-xl transition-all duration-200 group relative overflow-hidden",
                                isActive
                                    ? "bg-primary/10 text-primary dark:bg-white/10 dark:text-white"
                                    : "text-muted-foreground hover:bg-white/5 hover:text-foreground"
                            )}
                        >
                            {isActive && (
                                <motion.div
                                    layoutId="sidebar-active"
                                    className="absolute left-0 w-1 h-6 bg-primary dark:bg-amber-500 rounded-r-full"
                                    initial={false}
                                    transition={{ type: "spring", stiffness: 300, damping: 30 }}
                                />
                            )}
                            <item.icon size={20} className={cn("shrink-0", isActive && "text-primary dark:text-amber-500")} />

                            {isOpen && (
                                <span className="font-medium text-sm whitespace-nowrap">
                                    {item.name}
                                </span>
                            )}
                        </Link>
                    );
                })}
            </nav>

            <div className="p-4 mt-auto">
                <button className={cn(
                    "flex items-center gap-3 px-3 py-2.5 rounded-xl w-full transition-colors text-muted-foreground hover:bg-destructive/10 hover:text-destructive",
                    !isOpen && "justify-center"
                )}>
                    <LogOut size={20} />
                    {isOpen && <span className="font-medium text-sm">Sign out</span>}
                </button>
            </div>
        </motion.div>
    );
}
