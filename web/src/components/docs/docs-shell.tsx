"use client";

import { useState } from "react";
import { motion, type Variants } from "framer-motion";

import { DocsSidebar } from "@/components/docs/docs-sidebar";
import { DocsToc } from "@/components/docs/docs-toc";
import { Copy, Check, Terminal } from "lucide-react";
import { Button } from "@/components/ui/button";

export function DocsShell({ children }: { children: React.ReactNode }) {
  const [copied, setCopied] = useState(false);

  const handleCopy = () => {
    navigator.clipboard.writeText(window.location.href);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const containerVariants: Variants = {
    hidden: { opacity: 0 },
    show: {
      opacity: 1,
      transition: { staggerChildren: 0.1 }
    }
  };

  const itemVariants: Variants = {
    hidden: { opacity: 0, y: 10 },
    show: { opacity: 1, y: 0, transition: { duration: 0.4, ease: "easeOut" } }
  };

  return (
    <div className="grid lg:grid-cols-[240px_minmax(0,1fr)] xl:grid-cols-[240px_minmax(0,1fr)_240px] gap-10 xl:gap-24 relative items-start pt-8 lg:pt-12 pb-24">
      {/* Left Sidebar */}
      <div className="hidden lg:block sticky top-28 h-[calc(100vh-8rem)] overflow-y-auto pr-4 scrollbar-hide">
        <DocsSidebar />
      </div>

      {/* Main Content */}
      <motion.main
        variants={containerVariants}
        initial="hidden"
        animate="show"
        className="min-w-0 max-w-3xl w-full mx-auto lg:mx-0 relative"
      >
        {/* Subtle background glow for the documentation track */}
        <div className="absolute top-0 left-1/2 -translate-x-1/2 w-full max-w-2xl h-[400px] bg-primary/5 rounded-full blur-[100px] -z-10 pointer-events-none"></div>

        <motion.div variants={itemVariants} className="flex items-center justify-between mb-8 pb-4 border-b border-border/50">
          <div className="flex flex-col gap-1">
            <span className="text-xs font-mono tracking-widest text-primary uppercase">Documentation</span>
          </div>

          <Button
            variant="outline"
            size="sm"
            onClick={handleCopy}
            className="h-8 text-xs font-medium border-white/10 bg-black/40 hover:bg-white/10 backdrop-blur-md gap-2 rounded-lg transition-all"
          >
            {copied ? (
              <>
                <Check className="size-3 text-emerald-500" />
                <span className="text-emerald-500">Copié</span>
              </>
            ) : (
              <>
                <Copy className="size-3 text-muted-foreground" />
                <span className="text-muted-foreground">Copier l'URL</span>
              </>
            )}
          </Button>
        </motion.div>

        <motion.article
          variants={itemVariants}
          className="
            prose prose-slate dark:prose-invert max-w-none 
            prose-headings:font-bold prose-headings:tracking-tight 
            prose-a:text-primary hover:prose-a:text-primary/80 prose-a:transition-colors
            prose-pre:relative prose-pre:overflow-hidden
            prose-pre:border prose-pre:bg-black/40 prose-pre:backdrop-blur-xl prose-pre:border-white/10 
            prose-pre:shadow-2xl prose-pre:shadow-black/50
            prose-p:text-[16px] prose-p:leading-relaxed prose-p:text-zinc-400 
            prose-li:text-[16px] prose-li:text-zinc-400
            prose-strong:text-zinc-200 prose-code:text-primary prose-code:bg-primary/10 prose-code:px-1.5 prose-code:py-0.5 prose-code:rounded-md prose-code:before:content-none prose-code:after:content-none
            text-foreground
          "
        >
          {children}
        </motion.article>
      </motion.main>

      {/* Right Sidebar (TOC) */}
      <div className="hidden xl:block sticky top-28 h-[calc(100vh-8rem)] overflow-y-auto pl-4">
        <DocsToc />
      </div>
    </div>
  );
}
