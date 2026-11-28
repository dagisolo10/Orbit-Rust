import { cn } from "cn";
import type { ReactNode } from "react";

type PageHeaderProps = {
    section: string;
    index?: string;
    title: string;
    description?: ReactNode;
    actions?: ReactNode;
    className?: string;
};

export function PageHeader({ section, index, title, description, actions, className }: PageHeaderProps) {
    return (
        <header className={cn("animate-rise border-line border-b pb-5", className)}>
            <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
                <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2.5">
                        <span className="label-mono text-ink-muted">
                            <span className="text-accent">●</span> ORBIT / {section}
                        </span>
                        {index ? <span className="border-line text-ink-muted rounded-[1px] border px-1 py-px font-mono text-[9px] tracking-[0.14em]">{index}</span> : null}
                    </div>
                    <h1 className="text-ink mt-2.5 text-[26px] leading-[1.05] font-semibold tracking-tight">{title}</h1>
                    {description ? <p className="text-ink-soft mt-2 max-w-2xl text-[13px] leading-relaxed">{description}</p> : null}
                </div>

                {actions ? <div className="flex flex-wrap items-center gap-2">{actions}</div> : null}
            </div>
        </header>
    );
}
