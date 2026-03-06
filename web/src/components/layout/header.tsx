"use client";

import { motion } from "framer-motion";
import { Bell, Search, Sun, Moon } from "lucide-react";
import { useTheme } from "next-themes";
import { useEffect, useState } from "react";
import Image from "next/image";

export function Header() {
    const { theme, setTheme } = useTheme();
    const [mounted, setMounted] = useState(false);

    useEffect(() => setMounted(true), []);

    return (
        <motion.header
            initial={{ y: -50, opacity: 0 }}
            animate={{ y: 0, opacity: 1 }}
            className="h-16 shrink-0 glass z-10 sticky top-0 px-4 md:px-8 flex items-center justify-between"
        >
            {/* Left side: Search */}
            <div className="flex-1 max-w-lg hidden md:flex items-center group">
                <div className="relative w-full">
                    <Search className="absolute left-3 top-1/2 -translate-y-1/2 text-muted-foreground w-4 h-4 transition-colors group-hover:text-primary" />
                    <input
                        type="text"
                        placeholder="Search devices, agents, sessions..."
                        className="w-full bg-black/5 dark:bg-white/5 border border-border/50 rounded-full pl-10 pr-4 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all text-foreground placeholder-muted-foreground"
                    />
                </div>
            </div>

            {/* Right side: Actions & Profile */}
            <div className="flex items-center gap-3 ml-auto">
                <button
                    onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
                    className="p-2.5 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors text-muted-foreground hover:text-foreground"
                >
                    {mounted ? (
                        theme === 'dark' ? <Sun size={18} /> : <Moon size={18} />
                    ) : (
                        <div className="w-[18px] h-[18px]" />
                    )}
                </button>

                <button className="relative p-2.5 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors text-muted-foreground hover:text-foreground">
                    <Bell size={18} />
                    <span className="absolute top-2 right-2.5 w-2 h-2 rounded-full bg-red-500 animate-pulse border border-background"></span>
                </button>

                <div className="h-4 w-px bg-border/60 mx-1"></div>

                <button className="flex items-center gap-2 pl-2 pr-1 py-1 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors">
                    <div className="flex flex-col items-end hidden sm:flex">
                        <span className="text-sm font-medium leading-none mb-1 text-foreground">Admin User</span>
                        <span className="text-xs text-muted-foreground leading-none">Superadmin</span>
                    </div>
                    <div className="relative w-8 h-8 rounded-full overflow-hidden border border-border/50 bg-white">
                        <Image
                            src="https://avatars.githubusercontent.com/u/1?v=4"
                            alt="User avatar"
                            fill
                            className="object-cover"
                            sizes="32px"
                        />
                    </div>
                </button>
            </div>
        </motion.header>
    );
}
