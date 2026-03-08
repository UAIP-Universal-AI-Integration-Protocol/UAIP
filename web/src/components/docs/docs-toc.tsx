"use client";

import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";

interface TocItem {
    id: string;
    title: string;
    level: number;
}

export function DocsToc() {
    const [headings, setHeadings] = useState<TocItem[]>([]);
    const [activeId, setActiveId] = useState<string>("");

    useEffect(() => {
        // Generate TOC from rendered article headings
        const elements = document.querySelectorAll("article h2, article h3");
        const newHeadings: TocItem[] = [];

        elements.forEach((elem) => {
            // Auto-assign ID if none exists
            if (!elem.id) {
                elem.id = elem.textContent
                    ?.toLowerCase()
                    .replace(/\s+/g, "-")
                    .replace(/[^\w-]/g, "") || "heading";
            }

            newHeadings.push({
                id: elem.id,
                title: elem.textContent || "",
                level: Number(elem.tagName.charAt(1)),
            });
        });

        setHeadings(newHeadings);

        // Setup intersection observer to track reading position
        const observer = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    if (entry.isIntersecting) {
                        setActiveId(entry.target.id);
                    }
                });
            },
            { rootMargin: "0px 0px -80% 0px" }
        );

        elements.forEach((elem) => observer.observe(elem));

        return () => observer.disconnect();
    }, []);

    return (
        <div className="space-y-6">
            <div className="space-y-4">
                <h4 className="font-semibold text-sm flex items-center gap-2 text-foreground">
                    <svg viewBox="0 0 24 24" fill="none" className="size-4" stroke="currentColor" strokeWidth="2">
                        <path strokeLinecap="round" strokeLinejoin="round" d="M4 6h16M4 12h16M4 18h7" />
                    </svg>
                    Sur cette page
                </h4>
                {headings.length > 0 ? (
                    <ul className="space-y-2.5 text-sm text-muted-foreground flex flex-col items-start border-l border-border pl-4">
                        {headings.map((heading) => (
                            <li key={heading.id} className={cn("transition-colors", heading.level === 3 && "ml-4")}>
                                <a
                                    href={`#${heading.id}`}
                                    className={cn(
                                        "hover:text-foreground transition-all duration-200",
                                        activeId === heading.id ? "text-cyan-500 font-medium" : "text-muted-foreground"
                                    )}
                                    onClick={(e) => {
                                        e.preventDefault();
                                        document.getElementById(heading.id)?.scrollIntoView({ behavior: "smooth" });
                                        setActiveId(heading.id);
                                    }}
                                >
                                    {heading.title}
                                </a>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="text-sm text-muted-foreground italic">Aucun en-tête</p>
                )}
            </div>
        </div>
    );
}
