import Link from "next/link";
import { Boxes } from "lucide-react";

const footerLinks = [
  { href: "/dashboard", label: "Workspace" },
  { href: "/dashboard/tenants", label: "Tenants" },
  { href: "https://github.com/UAIP-Universal-AI-Integration-Protocol/UAIP", label: "Repository" },
];

export function SiteFooter() {
  return (
    <footer className="border-t border-white/10 bg-black/20">
      <div className="mx-auto flex max-w-7xl flex-col gap-6 px-6 py-10 md:flex-row md:items-center md:justify-between">
        <div className="max-w-xl space-y-2">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-2xl bg-white/10">
              <Boxes className="h-5 w-5 text-cyan-300" />
            </div>
            <div>
              <p className="text-sm font-semibold text-foreground">UAIP Hub</p>
              <p className="text-sm text-muted-foreground">Secure orchestration for AI agents, devices, and automation runtimes.</p>
            </div>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-4 text-sm text-muted-foreground">
          {footerLinks.map((link) => (
            <Link
              key={link.href}
              href={link.href}
              className="transition-colors hover:text-foreground"
              target={link.href.startsWith("http") ? "_blank" : undefined}
              rel={link.href.startsWith("http") ? "noreferrer" : undefined}
            >
              {link.label}
            </Link>
          ))}
        </div>
      </div>
    </footer>
  );
}
