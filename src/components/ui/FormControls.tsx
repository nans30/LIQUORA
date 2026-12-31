import type {
  InputHTMLAttributes,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from "react";

interface FieldShellProps {
  id: string;
  label: string;
  hint?: string;
  error?: string;
}

export function TextInput({
  id,
  label,
  hint,
  error,
  className = "",
  ...props
}: FieldShellProps & InputHTMLAttributes<HTMLInputElement>) {
  return (
    <div className="space-y-1.5">
      <label htmlFor={id} className="block text-sm font-medium text-[#F5F5F5]">
        {label}
      </label>
      <input
        id={id}
        className={`w-full h-10 px-3.5 rounded-[6px] bg-[#121216] border text-sm text-[#F5F5F5] placeholder:text-[#92929D]/70 transition-colors ${
          error
            ? "border-[#EF4444] focus:border-[#EF4444]"
            : "border-white/12 hover:border-white/20 focus:border-[#00E5FF]"
        } ${className}`}
        {...props}
      />
      {error ? (
        <p role="alert" className="text-xs text-[#FCA5A5]">
          {error}
        </p>
      ) : hint ? (
        <p className="text-xs text-[#92929D]">{hint}</p>
      ) : null}
    </div>
  );
}

export function TextArea({
  id,
  label,
  hint,
  error,
  className = "",
  ...props
}: FieldShellProps & TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return (
    <div className="space-y-1.5">
      <label htmlFor={id} className="block text-sm font-medium text-[#F5F5F5]">
        {label}
      </label>
      <textarea
        id={id}
        className={`w-full min-h-24 p-3.5 rounded-[6px] bg-[#121216] border text-sm text-[#F5F5F5] placeholder:text-[#92929D]/70 resize-y transition-colors ${
          error
            ? "border-[#EF4444] focus:border-[#EF4444]"
            : "border-white/12 hover:border-white/20 focus:border-[#00E5FF]"
        } ${className}`}
        {...props}
      />
      {error ? (
        <p role="alert" className="text-xs text-[#FCA5A5]">
          {error}
        </p>
      ) : hint ? (
        <p className="text-xs text-[#92929D]">{hint}</p>
      ) : null}
    </div>
  );
}

interface SelectOption {
  value: string;
  label: string;
}

export function SelectField({
  id,
  label,
  hint,
  options,
  className = "",
  ...props
}: FieldShellProps &
  SelectHTMLAttributes<HTMLSelectElement> & { options: SelectOption[] }) {
  return (
    <div className="space-y-1.5">
      <label htmlFor={id} className="block text-sm font-medium text-[#F5F5F5]">
        {label}
      </label>
      <select
        id={id}
        className={`w-full h-10 px-3 rounded-[6px] bg-[#121216] border border-white/12 hover:border-white/20 focus:border-[#00E5FF] text-sm text-[#F5F5F5] transition-colors ${className}`}
        {...props}
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value} className="bg-[#121216] text-[#F5F5F5]">
            {opt.label}
          </option>
        ))}
      </select>
      {hint ? <p className="text-xs text-[#92929D]">{hint}</p> : null}
    </div>
  );
}

interface ToggleSwitchProps {
  id: string;
  label: string;
  description: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
}

export function ToggleSwitch({
  id,
  label,
  description,
  checked,
  onChange,
  disabled = false,
}: ToggleSwitchProps) {
  return (
    <div className="flex items-start justify-between gap-4 py-3 border-b border-white/[0.06] last:border-b-0">
      <div className="min-w-0">
        <label htmlFor={id} className="block text-sm font-medium text-[#F5F5F5]">
          {label}
        </label>
        <p className="mt-0.5 text-xs text-[#92929D] leading-relaxed">{description}</p>
      </div>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        disabled={disabled}
        onClick={() => onChange(!checked)}
        className={`relative mt-0.5 inline-flex h-6 w-11 shrink-0 items-center rounded-[4px] border transition-colors duration-150 ${
          checked
            ? "bg-[#00E5FF]/20 border-[#00E5FF]"
            : "bg-[#121216] border-white/16 hover:border-white/30"
        }`}
      >
        <span
          className={`inline-block h-4 w-4 rounded-[2px] transition-transform duration-150 ${
            checked
              ? "translate-x-[22px] bg-[#00E5FF]"
              : "translate-x-[3px] bg-[#92929D]"
          }`}
        />
      </button>
    </div>
  );
}
