import type { Metadata } from "next";
import { DocsShell } from "@/components/docs/docs-shell";
import { DocsHeader } from "@/components/docs/docs-header";

export const metadata: Metadata = {
  title: "Documentation",
  description: "UAIP platform documentation."
};

export default function DocsLayout({ children }: { children: React.ReactNode }) {
  return (
    <div className="min-h-screen text-foreground font-sans">
      <DocsHeader />
      <div className="mx-auto w-full max-w-[1536px] px-4 md:px-8">
        <DocsShell>{children}</DocsShell>
      </div>
    </div>
  );
}
