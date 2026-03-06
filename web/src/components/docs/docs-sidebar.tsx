"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { docsNavigation } from "@/lib/docs";
import { cn } from "@/lib/utils";
import { motion } from "framer-motion";

const docSections = [
  {
    title: "Get started",
    items: docsNavigation.slice(0, 2)
  },
  {
    title: "Core Protocol",
    items: docsNavigation.slice(2, 5)
  },
  {
    title: "Platform Features",
    items: docsNavigation.slice(5, 7)
  },
  {
    title: "Reference",
    items: docsNavigation.slice(7, 9)
  }
];

export function DocsSidebar() {
  const pathname = usePathname();

  return (
    <motion.aside
      initial={{ opacity: 0, x: -20 }}
      animate={{ opacity: 1, x: 0 }}
      transition={{ duration: 0.5, ease: "easeOut" }}
      className="h-fit rounded-2xl border border-border bg-muted/30 dark:border-white/10 dark:bg-white/5 backdrop-blur-xl p-5 shadow-sm dark:shadow-2xl"
    >
      <nav className="space-y-8">
        {docSections.map((section) => (
          <div key={section.title} className="space-y-4">
            <h3 className="font-semibold text-sm text-foreground mb-3">{section.title}</h3>
            <ul className="space-y-1">
              {section.items.map((entry) => {
                const active = pathname === entry.href;
                return (
                  <li key={entry.href}>
                    <Link
                      href={entry.href}
                      className={cn(
                        "block rounded-lg px-3 py-2 text-sm font-medium transition-all duration-200 relative",
                        active
                          ? "bg-cyan-500/10 text-cyan-600 dark:text-cyan-400 shadow-[inset_0_0_12px_rgba(6,182,212,0.1)]"
                          : "text-muted-foreground hover:bg-muted/50 dark:hover:bg-white/10 hover:text-foreground"
                      )}
                    >
                      {active && (
                        <motion.div
                          layoutId="activeTab"
                          className="absolute left-0 top-1/2 -translate-y-1/2 w-1 h-5 bg-cyan-500 rounded-r-full"
                          initial={{ opacity: 0 }}
                          animate={{ opacity: 1 }}
                          transition={{ duration: 0.3 }}
                        />
                      )}
                      <span className={cn("relative z-10", active ? "ml-1" : "")}>{entry.title}</span>
                    </Link>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
      </nav>
    </motion.aside>
  );
}
