import { useEffect, useRef, type ReactNode } from "react";
import { CloseIcon } from "@/components/icons/LiquoraIcons";

interface ModalProps {
  open: boolean;
  onClose: () => void;
  title: string;
  description?: string;
  children: ReactNode;
  footer?: ReactNode;
}

export function Modal({
  open,
  onClose,
  title,
  description,
  children,
  footer,
}: ModalProps) {
  const closeButtonRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!open) return;
    closeButtonRef.current?.focus();

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="liquora-modal-title"
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/70"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) {
          onClose();
        }
      }}
    >
      <div className="liquid-glass w-full max-w-lg rounded-[10px] shadow-[0_24px_60px_rgba(0,0,0,0.65)] overflow-hidden">
        <div className="flex items-start justify-between gap-4 px-5 py-4 border-b border-white/[0.08]">
          <div>
            <h2
              id="liquora-modal-title"
              className="font-display text-2xl font-bold tracking-wide text-[#F5F5F5] uppercase"
            >
              {title}
            </h2>
            {description ? (
              <p className="mt-0.5 text-xs text-[#92929D]">{description}</p>
            ) : null}
          </div>
          <button
            ref={closeButtonRef}
            type="button"
            aria-label="Close dialog"
            onClick={onClose}
            className="h-8 w-8 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.08] transition-colors"
          >
            <CloseIcon className="w-4 h-4" />
          </button>
        </div>

        <div className="p-5">{children}</div>

        {footer ? (
          <div className="px-5 py-3.5 bg-[#121216]/90 border-t border-white/[0.08] flex items-center justify-end gap-2">
            {footer}
          </div>
        ) : null}
      </div>
    </div>
  );
}
