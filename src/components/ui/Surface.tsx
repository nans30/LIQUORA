import type { HTMLAttributes, ReactNode } from "react";

interface SurfaceProps extends HTMLAttributes<HTMLDivElement> {
  variant?: "card" | "recessed" | "glass";
  padding?: "none" | "sm" | "md" | "lg";
  children: ReactNode;
}

const VARIANT_STYLES = {
  card: "bg-[#1A1A20] border border-white/[0.08] rounded-[8px]",
  recessed: "bg-[#121216] border border-white/[0.06] rounded-[8px]",
  glass: "liquid-glass rounded-[10px]",
};

const PADDING_STYLES = {
  none: "",
  sm: "p-3.5",
  md: "p-5",
  lg: "p-6",
};

export function Surface({
  variant = "card",
  padding = "md",
  className = "",
  children,
  ...props
}: SurfaceProps) {
  return (
    <div
      className={`${VARIANT_STYLES[variant]} ${PADDING_STYLES[padding]} ${className}`}
      {...props}
    >
      {children}
    </div>
  );
}
