"use client";

import { useState } from "react";

import { DocsSidebar } from "@/components/docs/docs-sidebar";
import { DocsToc } from "@/components/docs/docs-toc";
import { Copy, Check } from "lucide-react";
import { Button } from "@/components/ui/button";

export function DocsShell({ children }: { children: React.ReactNode }) {
  const [copied, setCopied] = useState(false);

  const handleCopy = () => {
    navigator.clipboard.writeText(window.location.href);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="grid lg:grid-cols-[240px_minmax(0,1fr)] xl:grid-cols-[240px_minmax(0,1fr)_240px] gap-10 xl:gap-24 relative items-start pt-8 lg:pt-12 pb-24">
      {/* Left Sidebar */}
      <div className="hidden lg:block sticky top-28 h-[calc(100vh-8rem)] overflow-y-auto pr-4 scrollbar-hide">
        <DocsSidebar />
      </div>

      {/* Main Content */}
      <main className="min-w-0 max-w-3xl w-full mx-auto lg:mx-0">
        <div className="flex items-center justify-between mb-8">
          {/* Breadcrumbs placeholder */}
          <div className="text-sm font-medium text-muted-foreground flex items-center gap-2">
            <span>Get started</span>
          </div>

          <Button
            variant="secondary"
            size="sm"
            onClick={handleCopy}
            className="h-8 text-xs font-medium border-border bg-muted hover:bg-muted/80 gap-2 rounded-md transition-all w-[120px]"
          >
            {copied ? (
              <>
                <Check className="size-3 text-green-500" />
                <span className="text-green-500">Copié !</span>
              </>
            ) : (
              <>
                <Copy className="size-3" />
                <span>Copier la page</span>
              </>
            )}
          </Button>
        </div>

        <article className="prose prose-slate dark:prose-invert max-w-none prose-headings:font-bold prose-headings:tracking-tight prose-a:text-cyan-500 hover:prose-a:text-cyan-400 prose-pre:border prose-pre:bg-muted prose-pre:border-border prose-pre:text-slate-900 dark:prose-pre:bg-black/50 dark:prose-pre:border-white/10 dark:prose-pre:text-slate-100 prose-pre:shadow-sm prose-p:text-[15px] prose-p:leading-7 prose-p:text-muted-foreground prose-li:text-[15px] prose-li:text-muted-foreground text-foreground">
          {children}
        </article>
      </main>

      {/* Right Sidebar (TOC) */}
      <div className="hidden xl:block sticky top-28 h-[calc(100vh-8rem)] overflow-y-auto pl-4">
        <DocsToc />
      </div>
    </div>
  );
}
