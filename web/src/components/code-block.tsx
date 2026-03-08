import { cn } from "@/lib/utils";

type CodeBlockProps = {
  code: string;
  className?: string;
};

export function CodeBlock({ code, className }: CodeBlockProps) {
  return (
    <pre className={cn("overflow-x-auto rounded-lg border border-border/80 bg-slate-950 p-4 text-sm text-slate-100", className)}>
      <code>{code}</code>
    </pre>
  );
}
