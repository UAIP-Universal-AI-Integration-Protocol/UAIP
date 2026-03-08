import Link from "next/link";
import Image from "next/image";
import { Search, Moon } from "lucide-react";
import { Button } from "@/components/ui/button";

export function DocsHeader() {
    return (
        <header className="sticky top-0 z-40 w-full border-b border-border bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60">
            <div className="flex h-16 items-center px-4 md:px-8 max-w-[1600px] mx-auto gap-8">
                {/* Logo */}
                <Link href="/" className="flex items-center gap-2 mr-4 group">
                    <Image src="/images/uaip-logo.png" alt="UAIP Logo" width={28} height={28} className="rounded-md object-contain transition-transform group-hover:scale-105" />
                    <span className="font-semibold tracking-tight text-sm">UAIP Protocol</span>
                </Link>

                {/* Top Nav Links (MCP Style) */}
                <nav className="hidden md:flex items-center gap-6 text-sm font-medium text-muted-foreground">
                    <Link href="/docs" className="text-foreground border-b-2 border-primary py-5">
                        Documentation
                    </Link>
                    <Link href="/docs/api" className="hover:text-foreground py-5 transition-colors">
                        API Reference
                    </Link>
                    <Link href="#" className="hover:text-foreground py-5 transition-colors">
                        Extensions
                    </Link>
                    <Link href="#" className="hover:text-foreground py-5 transition-colors">
                        Community
                    </Link>
                </nav>

                <div className="flex flex-1 items-center justify-end gap-4">
                    {/* Search Bar Placeholder */}
                    <div className="hidden lg:flex items-center gap-2 rounded-full border border-border bg-muted/50 dark:bg-muted/20 px-3 py-1.5 text-sm text-muted-foreground hover:bg-muted transition-colors cursor-text w-64 lg:w-80 shadow-sm">
                        <Search className="size-4" />
                        <span className="flex-1 text-left">Recherche...</span>
                        <kbd className="pointer-events-none inline-flex h-5 select-none items-center gap-1 rounded border border-border bg-background px-1.5 font-mono text-[10px] font-medium opacity-100 shadow-sm">
                            <span className="text-xs">Ctrl</span>K
                        </kbd>
                    </div>

                    <nav className="flex items-center gap-1.5">
                        <Link href="#" className="text-sm font-medium text-muted-foreground hover:text-foreground hidden sm:block px-3">
                            Blog
                        </Link>
                        <Link href="https://github.com/UAIP-Universal-AI-Integration-Protocol/UAIP" target="_blank" rel="noreferrer" className="text-sm font-medium text-muted-foreground hover:text-foreground hidden sm:block px-3">
                            GitHub
                        </Link>
                        <Button variant="ghost" className="size-8 p-0 text-muted-foreground hover:text-foreground relative flex items-center justify-center">
                            <Moon className="size-4" />
                            <span className="sr-only">Toggle theme</span>
                        </Button>
                    </nav>
                </div>
            </div>
        </header>
    );
}
