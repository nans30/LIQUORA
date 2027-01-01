import type { SVGProps } from "react";

type IconProps = SVGProps<SVGSVGElement>;

function BaseIcon({ children, className = "w-4 h-4", ...props }: IconProps) {
  return (
    <svg
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="square"
      strokeLinejoin="miter"
      aria-hidden="true"
      className={className}
      {...props}
    >
      {children}
    </svg>
  );
}

export function HomeIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M3 9.2L10 3l7 6.2V17h-4.8v-4.8H7.8V17H3V9.2z" />
    </BaseIcon>
  );
}

export function LibraryIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="3" y="3" width="4" height="14" />
      <rect x="8.5" y="3" width="3.5" height="14" />
      <path d="M13.5 3.4l3.5 13.2" />
    </BaseIcon>
  );
}

export function PulseIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M2.5 10.5h3.5l2.2-5.5 3.4 10 2.2-4.5h3.7" />
    </BaseIcon>
  );
}

export function DownloadIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M10 3v9.5M6.2 9.2L10 13l3.8-3.8" />
      <path d="M3.5 15.5h13" />
    </BaseIcon>
  );
}

export function VaultIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M10 2.8l6.2 2.4v4.6c0 3.7-2.6 6.2-6.2 7.4-3.6-1.2-6.2-3.7-6.2-7.4V5.2L10 2.8z" />
      <circle cx="10" cy="9.5" r="2" />
    </BaseIcon>
  );
}

export function CollectionIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M2.5 5h6l1.8 2H17.5v9h-15V5z" />
    </BaseIcon>
  );
}

export function PassportIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="3" y="3" width="14" height="14" />
      <circle cx="10" cy="8.2" r="2.3" />
      <path d="M6.2 14.5c.7-1.9 2.1-2.8 3.8-2.8s3.1.9 3.8 2.8" />
    </BaseIcon>
  );
}

export function DesignSystemIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="3" y="3" width="6" height="6" />
      <rect x="11" y="3" width="6" height="6" />
      <rect x="3" y="11" width="6" height="6" />
      <path d="M11 14h6M14 11v6" />
    </BaseIcon>
  );
}

export function SettingsIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <circle cx="10" cy="10" r="2.7" />
      <path d="M10 2.5v2.2M10 15.3v2.2M2.5 10h2.2M15.3 10h2.2M4.7 4.7l1.6 1.6M13.7 13.7l1.6 1.6M15.3 4.7l-1.6 1.6M6.3 13.7l-1.6 1.6" />
    </BaseIcon>
  );
}

export function TrophyIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M6 3h8v5.2a4 4 0 0 1-8 0V3z" />
      <path d="M6 5H3.5v2.2A2.5 2.5 0 0 0 6 9.5M14 5h2.5v2.2A2.5 2.5 0 0 1 14 9.5" />
      <path d="M10 12.2V16M7 16.5h6" />
    </BaseIcon>
  );
}

export function DatabaseIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <ellipse cx="10" cy="5" rx="6" ry="2.2" />
      <path d="M4 5v10c0 1.2 2.7 2.2 6 2.2s6-1 6-2.2V5" />
      <path d="M4 10c0 1.2 2.7 2.2 6 2.2s6-1 6-2.2" />
    </BaseIcon>
  );
}

export function SidebarToggleIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="2.5" y="3.5" width="15" height="13" />
      <path d="M7.5 3.5v13" />
    </BaseIcon>
  );
}

export function RefreshIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M16.2 7.5A6.5 6.5 0 1 0 16 12.8" />
      <path d="M16.5 3.8v3.9h-3.9" />
    </BaseIcon>
  );
}

export function PlayIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M6 4.2l10 5.8-10 5.8V4.2z" fill="currentColor" stroke="none" />
    </BaseIcon>
  );
}

export function PlusIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M10 4v12M4 10h12" />
    </BaseIcon>
  );
}

export function SearchIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <circle cx="9" cy="9" r="5.2" />
      <path d="M13 13l4 4" />
    </BaseIcon>
  );
}

export function GridViewIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="3" y="3" width="5.5" height="5.5" />
      <rect x="11.5" y="3" width="5.5" height="5.5" />
      <rect x="3" y="11.5" width="5.5" height="5.5" />
      <rect x="11.5" y="11.5" width="5.5" height="5.5" />
    </BaseIcon>
  );
}

export function ListViewIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M3 5h14M3 10h14M3 15h14" />
    </BaseIcon>
  );
}

export function StarIcon({ filled = false, ...props }: IconProps & { filled?: boolean }) {
  return (
    <BaseIcon {...props}>
      <path
        d="M10 2.8l2.2 4.5 5 .7-3.6 3.5.9 5-4.5-2.4-4.5 2.4.9-5L2.8 8l5-.7L10 2.8z"
        fill={filled ? "currentColor" : "none"}
      />
    </BaseIcon>
  );
}

export function BackIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M15.5 10H4.5M9 5.5L4.5 10 9 14.5" />
    </BaseIcon>
  );
}

export function EditIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M13.5 3.5l3 3L7 16H4v-3l9.5-9.5z" />
    </BaseIcon>
  );
}

export function TrashIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M4 5.5h12M7.5 5.5V3.5h5v2M5.5 5.5l.8 11h7.4l.8-11" />
    </BaseIcon>
  );
}

export function FolderOpenIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M2.5 5.5h5.5l1.6 1.8H17v2.2H4.2L2.5 15V5.5z" />
      <path d="M2.5 15h12.8l2.2-5.5H4.8L2.5 15z" />
    </BaseIcon>
  );
}

export function EyeOffIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M3 3l14 14M6.5 6.8C4.8 7.7 3.5 9.1 2.8 10c1.4 2.1 4.1 4 7.2 4 1.3 0 2.6-.3 3.7-.9M9.7 6.1C12.9 6.2 15.6 8 17.2 10c-.5.8-1.2 1.6-2.1 2.3" />
    </BaseIcon>
  );
}

export function ImageIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="2.5" y="3.5" width="15" height="13" />
      <circle cx="7" cy="7.5" r="1.2" />
      <path d="M3 14.5l4.2-4 3 2.8 2.4-2.1L17 15" />
    </BaseIcon>
  );
}

export function MinimizeIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M4 10h12" />
    </BaseIcon>
  );
}

export function MaximizeIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="4" y="4" width="12" height="12" />
    </BaseIcon>
  );
}

export function RestoreIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <rect x="4" y="6.5" width="9.5" height="9.5" />
      <path d="M6.5 6.5V4H16v9.5h-2.5" />
    </BaseIcon>
  );
}

export function FullscreenIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M3.5 7.5v-4h4M12.5 3.5h4v4M16.5 12.5v4h-4M7.5 16.5h-4v-4" />
    </BaseIcon>
  );
}

export function CloseIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M4.5 4.5l11 11M15.5 4.5l-11 11" />
    </BaseIcon>
  );
}

export function CheckIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M4 10.5l4 4L16 5.5" />
    </BaseIcon>
  );
}

export function AlertIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M10 3L2.5 16.5h15L10 3z" />
      <path d="M10 8v4M10 14.2v.4" />
    </BaseIcon>
  );
}

export function WorkshopIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M10 2.6l6.4 3.7v7.4L10 17.4l-6.4-3.7V6.3L10 2.6z" />
      <path d="M3.6 6.3L10 10l6.4-3.7M10 10v7.4" />
    </BaseIcon>
  );
}

export function GamepadIcon(props: IconProps) {
  return (
    <BaseIcon {...props}>
      <path d="M4.2 6.5h11.6l1.7 7.2a2.2 2.2 0 0 1-3.6 2.1l-1.9-1.6H8l-1.9 1.6a2.2 2.2 0 0 1-3.6-2.1l1.7-7.2z" />
      <path d="M6.5 10h2.6M7.8 8.7v2.6" />
      <circle cx="13.2" cy="9.4" r="0.7" fill="currentColor" stroke="none" />
      <circle cx="14.6" cy="10.8" r="0.7" fill="currentColor" stroke="none" />
    </BaseIcon>
  );
}

export function InkoEyeMark(props: IconProps) {
  return (
    <svg
      viewBox="0 0 28 28"
      fill="none"
      aria-hidden="true"
      className={props.className ?? "w-6 h-6"}
      {...props}
    >
      <path
        d="M2.5 14C5.5 8.5 10.2 6.5 14 6.5c4.2 0 8.5 2 11.5 7.5-3 5.5-7.3 7.5-11.5 7.5-3.8 0-8.5-2-11.5-7.5z"
        stroke="#F5F5F5"
        strokeWidth="2.1"
      />
      <path d="M11.6 10.4L18 14l-6.4 3.6v-7.2z" fill="#00E5FF" />
    </svg>
  );
}
