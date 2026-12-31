import type { ButtonHTMLAttributes, ReactNode } from "react";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "lg";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
  leftIcon?: ReactNode;
}

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary:
    "bg-[#00E5FF] text-[#0A0A0C] font-semibold border border-[#00E5FF] hover:bg-[#33ECFF] active:bg-[#00C8E0] shadow-[0_0_20px_-6px_rgba(0,229,255,0.45)]",
  secondary:
    "bg-[#1A1A20] text-[#F5F5F5] font-medium border border-white/12 hover:bg-[#23232C] hover:border-white/22 active:bg-[#16161C]",
  ghost:
    "bg-transparent text-[#92929D] font-medium border border-transparent hover:bg-white/[0.06] hover:text-[#F5F5F5] active:bg-white/[0.09]",
  danger:
    "bg-[#2A1418] text-[#FCA5A5] font-medium border border-[#EF4444]/35 hover:bg-[#3B181E] hover:border-[#EF4444]/60 active:bg-[#241014]",
};

const SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: "h-8 px-3 text-xs gap-1.5 rounded-[4px]",
  md: "h-10 px-4 text-sm gap-2 rounded-[6px]",
  lg: "h-11 px-5 text-sm gap-2.5 rounded-[6px]",
};

export function Button({
  variant = "secondary",
  size = "md",
  loading = false,
  leftIcon,
  disabled,
  className = "",
  children,
  type = "button",
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      disabled={disabled || loading}
      className={`inline-flex items-center justify-center whitespace-nowrap transition-colors duration-150 disabled:opacity-45 ${VARIANT_CLASSES[variant]} ${SIZE_CLASSES[size]} ${className}`}
      {...props}
    >
      {loading ? (
        <span
          aria-hidden="true"
          className="h-3.5 w-3.5 rounded-full border-2 border-current border-t-transparent animate-spin"
        />
      ) : (
        leftIcon
      )}
      <span>{children}</span>
    </button>
  );
}
