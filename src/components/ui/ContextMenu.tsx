import { useEffect } from "react";

export interface ContextMenuItem {
  id: string;
  label: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  onSelect: () => void;
}

interface ContextMenuProps {
  open: boolean;
  x: number;
  y: number;
  items: ContextMenuItem[];
  onClose: () => void;
}

export function ContextMenu({ open, x, y, items, onClose }: ContextMenuProps) {
  useEffect(() => {
    if (!open) return;

    const handleClose = () => onClose();
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };

    window.addEventListener("click", handleClose);
    window.addEventListener("keydown", handleKey);
    window.addEventListener("resize", handleClose);
    return () => {
      window.removeEventListener("click", handleClose);
      window.removeEventListener("keydown", handleKey);
      window.removeEventListener("resize", handleClose);
    };
  }, [open, onClose]);

  if (!open) return null;

  const clampedX = Math.min(x, window.innerWidth - 220);
  const clampedY = Math.min(y, window.innerHeight - items.length * 38 - 16);

  return (
    <div
      role="menu"
      style={{ left: Math.max(8, clampedX), top: Math.max(8, clampedY) }}
      className="fixed z-50 w-52 liquid-glass rounded-[8px] py-1.5 shadow-[0_18px_40px_rgba(0,0,0,0.6)]"
      onClick={(e) => e.stopPropagation()}
    >
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="menuitem"
          disabled={item.disabled}
          onClick={() => {
            item.onSelect();
            onClose();
          }}
          className={`w-full px-3 py-2 text-left text-xs flex items-center justify-between gap-3 transition-colors disabled:opacity-40 ${
            item.danger
              ? "text-[#FCA5A5] hover:bg-red-500/15"
              : "text-[#F5F5F5] hover:bg-white/[0.08]"
          }`}
        >
          <span>{item.label}</span>
          {item.shortcut ? (
            <span className="font-mono text-[10px] text-[#92929D]">
              {item.shortcut}
            </span>
          ) : null}
        </button>
      ))}
    </div>
  );
}
