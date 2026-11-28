import { cn } from "cn";

export function Skeleton({ className }: { className?: string }) {
    return (
        <div className={cn("bg-panel-raised relative overflow-hidden rounded-[2px]", className)} aria-hidden>
            <div className="animate-sweep absolute inset-y-0 left-0 w-1/3 bg-linear-to-r from-transparent via-white/5.5 to-transparent" />
        </div>
    );
}
