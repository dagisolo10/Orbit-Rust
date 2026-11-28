import { cn } from "cn";
import { X } from "lucide-react";
import type { ReactNode } from "react";

/** Active-filter token shared by the project and workspace explorers. */
export function FilterChip({ label, onClear, className }: { label: ReactNode; onClear: () => void; className?: string }) {
    return (
        <span className={cn("border-line bg-panel-inset text-ink-soft inline-flex items-center gap-1.5 rounded-[2px] border py-0.5 pr-0.5 pl-2", className)}>
            {label}
            <button type="button" onClick={onClear} aria-label="Clear filter" className="text-ink-muted hover:text-ink focus-visible:ring-accent inline-flex size-5 items-center justify-center rounded-[1px] transition-colors outline-none hover:bg-white/6 focus-visible:ring-1">
                <X className="size-2.5" />
            </button>
        </span>
    );
}
