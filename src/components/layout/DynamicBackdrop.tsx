import { resolveMediaSrc } from "@/lib/ipc";

interface DynamicBackdropProps {
  imagePath: string | null;
}

export function DynamicBackdrop({ imagePath }: DynamicBackdropProps) {
  const src = resolveMediaSrc(imagePath);

  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 overflow-hidden bg-[#0A0A0C]"
    >
      {src ? (
        <img
          src={src}
          alt=""
          width={1280}
          height={720}
          className="h-full w-full object-cover scale-105 opacity-22 blur-[28px] transition-opacity duration-500"
        />
      ) : null}
      <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_top_right,rgba(0,229,255,0.06),transparent_48%),linear-gradient(180deg,rgba(10,10,12,0.72)_0%,rgba(10,10,12,0.92)_48%,#0A0A0C_100%)]" />
    </div>
  );
}
