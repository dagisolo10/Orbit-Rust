import { Kbd } from "@/components/ui/kbd";
import { cn } from "cn";
import { Search, X } from "lucide-react";
import type { RefObject } from "react";

type SearchFieldProps = {
    value: string;
    onChange: (value: string) => void;
    placeholder: string;
    ariaLabel: string;
    inputRef?: RefObject<HTMLInputElement | null>;
    className?: string;
};

/**
 * Search input owned by a single view. Each tab keeps its own term so a search
 * in Projects never leaks into Favorites or Workspaces.
 */
export function SearchField({ value, onChange, placeholder, ariaLabel, inputRef, className }: SearchFieldProps) {
    return (
        <div className={cn("relative flex w-full items-center sm:w-56 lg:w-96", className)}>
            <Search className="text-ink-muted pointer-events-none absolute left-2.5 size-3.5" strokeWidth={1.9} />
            <input
                ref={inputRef}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                placeholder={placeholder}
                spellCheck={false}
                aria-label={ariaLabel}
                className="border-line bg-panel-inset text-ink placeholder:text-ink-muted/80 hover:border-line-strong focus:border-accent/70 focus:bg-panel focus:ring-accent/30 h-7 w-full rounded-[2px] border pr-14 pl-8 font-mono text-[11px] transition-colors outline-none focus:ring-1"
            />
            <span className="absolute right-1.5 flex items-center gap-1">
                {value ? (
                    <button type="button" aria-label="Clear search" onClick={() => onChange("")} className="text-ink-muted hover:text-ink inline-flex size-4 items-center justify-center rounded-[1px] transition-colors hover:bg-white/6">
                        <X className="size-3" />
                    </button>
                ) : (
                    <>
                        <Kbd>Ctrl</Kbd>
                        <Kbd>K</Kbd>
                    </>
                )}
            </span>
        </div>
    );
}
