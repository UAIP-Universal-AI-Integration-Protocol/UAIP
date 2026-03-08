"use client"

import Link from "next/link"
import { usePathname, useRouter } from "next/navigation"
import {
    Activity,
    Bot,
    Building2,
    Cpu,
    Film,
    History,
    LayoutDashboard,
    LogIn,
    LogOut,
    Menu,
    Plug,
    Search,
    Server,
    Settings,
    Shield,
    Workflow,
} from "lucide-react"

import { Button } from "@/components/ui/button"
import { Sheet, SheetContent, SheetTrigger } from "@/components/ui/sheet"
import { useAuthStore } from "@/lib/store"
import { cn } from "@/lib/utils"

const routes = [
    {
        label: "Dashboard",
        icon: LayoutDashboard,
        href: "/dashboard",
        color: "text-sky-500",
    },
    {
        label: "Device Registry",
        icon: Server,
        href: "/dashboard/devices",
        color: "text-violet-500",
    },
    {
        label: "Discovery",
        icon: Search,
        href: "/dashboard/discovery",
        color: "text-lime-500",
    },
    {
        label: "Tenants",
        icon: Building2,
        href: "/dashboard/tenants",
        color: "text-teal-500",
    },
    {
        label: "Intelligence",
        icon: Cpu,
        href: "/dashboard/intelligence",
        color: "text-emerald-500",
    },
    {
        label: "Agents",
        icon: Bot,
        href: "/dashboard/agents",
        color: "text-cyan-500",
    },
    {
        label: "Automation",
        icon: Workflow,
        href: "/dashboard/automation",
        color: "text-amber-500",
    },
    {
        label: "Integrations",
        icon: Plug,
        href: "/dashboard/integrations",
        color: "text-indigo-500",
    },
    {
        label: "Media",
        icon: Film,
        href: "/dashboard/media",
        color: "text-rose-500",
    },
    {
        label: "Activity",
        icon: History,
        href: "/dashboard/activity",
        color: "text-slate-500",
    },
    {
        label: "Security",
        icon: Shield,
        href: "/dashboard/security",
        color: "text-pink-700",
    },
    {
        label: "Telemetry",
        icon: Activity,
        href: "/dashboard/telemetry",
        color: "text-orange-700",
    },
    {
        label: "Settings",
        icon: Settings,
        href: "/dashboard/settings",
    },
]

type SidebarProps = React.HTMLAttributes<HTMLDivElement>

export function AppSidebar({ className }: SidebarProps) {
    const pathname = usePathname()
    const router = useRouter()
    const { user, logout, isAuthenticated } = useAuthStore()

    const handleLogout = () => {
        logout()
        router.push("/auth/login")
    }

    return (
        <div className={cn("pb-12 h-full border-r border-white/5 bg-background/40 backdrop-blur-2xl shadow-xl flex flex-col justify-between transition-all duration-300", className)}>
            <div className="space-y-4 py-4">
                <div className="px-3 py-2">
                    <div className="flex items-center px-4 mb-6">
                        <Cpu className="h-6 w-6 mr-2" />
                        <h2 className="text-xl font-bold tracking-tight">UAIP Hub</h2>
                    </div>
                    <div className="space-y-1.5 px-2">
                        {routes.map((route) => {
                            const isActive = pathname === route.href || pathname.startsWith(`${route.href}/`)

                            return (
                                <Button
                                    key={route.href}
                                    variant="ghost"
                                    className={cn(
                                        "w-full justify-start rounded-xl transition-all duration-300 group relative overflow-hidden",
                                        isActive
                                            ? "bg-primary/10 text-primary dark:bg-white/10 dark:text-white"
                                            : "text-muted-foreground hover:bg-white/5 hover:text-foreground"
                                    )}
                                    asChild
                                >
                                    <Link href={route.href}>
                                        {isActive && (
                                            <div className="absolute left-0 top-1/2 -translate-y-1/2 w-1 h-6 bg-primary rounded-r-full shadow-[0_0_10px_rgba(var(--primary),0.5)]" />
                                        )}
                                        <route.icon className={cn("mr-3 h-5 w-5 transition-colors", isActive ? "text-primary dark:text-amber-500" : route.color)} />
                                        <span className={cn("font-medium", isActive && "font-semibold")}>{route.label}</span>
                                    </Link>
                                </Button>
                            )
                        })}
                    </div>
                </div>
            </div>

            <div className="px-3 py-2">
                {isAuthenticated ? (
                    <>
                        <div className="flex items-center gap-3 px-4 py-3 mb-2 rounded-xl bg-black/20 border border-white/5 backdrop-blur-md">
                            <div className="h-9 w-9 rounded-full bg-gradient-to-tr from-primary to-accent flex items-center justify-center text-white text-xs font-bold shadow-lg">
                                {user?.email?.[0].toUpperCase() || "U"}
                            </div>
                            <div className="flex flex-col overflow-hidden">
                                <span className="text-sm font-semibold truncate max-w-[140px] text-foreground">{user?.email || "Guest"}</span>
                                <span className="text-xs text-muted-foreground capitalize">{user?.role || "Viewer"}</span>
                            </div>
                        </div>
                        <Button
                            variant="ghost"
                            className="w-full justify-start rounded-xl text-muted-foreground hover:text-destructive hover:bg-destructive/10 transition-all duration-300"
                            onClick={handleLogout}
                        >
                            <LogOut className="mr-3 h-5 w-5" />
                            Logout
                        </Button>
                    </>
                ) : (
                    <Button variant="default" className="w-full justify-start rounded-xl shadow-lg hover:shadow-primary/25 transition-all duration-300" asChild>
                        <Link href="/auth/login">
                            <LogIn className="mr-3 h-5 w-5" />
                            Log In
                        </Link>
                    </Button>
                )}
            </div>
        </div>
    )
}

export function MobileSidebar() {
    return (
        <Sheet>
            <SheetTrigger asChild>
                <Button variant="ghost" size="icon" className="md:hidden">
                    <Menu className="h-5 w-5" />
                </Button>
            </SheetTrigger>
            <SheetContent side="left" className="p-0 w-72">
                <AppSidebar />
            </SheetContent>
        </Sheet>
    )
}
