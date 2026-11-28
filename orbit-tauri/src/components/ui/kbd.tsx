import { cn } from "cn";
import type { ReactNode } from "react";

export function Kbd({ children, className }: { children: ReactNode; className?: string }) {
    return <kbd className={cn("border-line bg-panel-inset text-ink-muted inline-flex h-4.5 min-w-4.5 items-center justify-center rounded-[2px] border px-1 font-mono text-[10px] leading-none font-medium tracking-[0.04em]", className)}>{children}</kbd>;
}
