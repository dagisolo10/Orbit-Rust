import { cn } from "cn";
import type { CSSProperties } from "react";

type MonogramProps = {
    name: string;
    size?: "sm" | "md" | "lg";
    className?: string;
};

export function Monogram({ name, size = "md", className }: MonogramProps) {
    const hue = hueFromString(name);
    const dimensions = size === "lg" ? "size-10 text-[13px]" : size === "sm" ? "size-6 text-[9px]" : "size-8 text-[11px]";

    const style: CSSProperties = {
        backgroundColor: `hsl(${hue} 22% 13%)`,
        color: `hsl(${hue} 38% 74%)`,
        borderColor: `hsl(${hue} 24% 24%)`,
        borderLeftColor: `hsl(${hue} 42% 48%)`,
    };

    return (
        <span aria-hidden style={style} className={cn("inline-flex shrink-0 items-center justify-center rounded-[2px] border border-l-2 font-mono font-semibold tracking-[0.02em] uppercase", dimensions, className)}>
            {getMonogram(name)}
        </span>
    );
}

function getMonogram(name: string): string {
    const cleaned = name
        .replace(/^@/, "")
        .replace(/[^a-zA-Z0-9]+/g, " ")
        .trim();
    if (!cleaned) return "?";
    const words = cleaned.split(/\s+/);
    if (words.length === 1) {
        const word = words[0];
        return word.length <= 2 ? word.toUpperCase() : `${word[0]}${word[1]}`.toUpperCase();
    }
    return `${words[0][0]}${words[1][0]}`.toUpperCase();
}

function hueFromString(value: string): number {
    let hash = 0;
    for (let index = 0; index < value.length; index += 1) {
        hash = (hash << 5) - hash + value.charCodeAt(index);
        hash |= 0;
    }
    return Math.abs(hash) % 360;
}
