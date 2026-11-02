import type { ReactNode } from "react";
import { Flame, Minus, Plus } from "lucide-react";

import type { Lang } from "./i18n";
import { fill, dict } from "./i18n";

export function BrandMark({
  muted = false,
  tone,
}: {
  muted?: boolean;
  tone?: "warning" | "danger";
}) {
  const className = [
    "brand__mark",
    muted ? "brand__mark--muted" : "",
    tone === "warning" ? "brand__mark--warning" : "",
    tone === "danger" ? "brand__mark--danger" : "",
  ]
    .filter(Boolean)
    .join(" ");
  return (
    <div className={className} aria-hidden="true">
      <Flame />
    </div>
  );
}

export function Switch({
  checked,
  onChange,
  label,
  disabled = false,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <button
      className={`switch${checked ? " switch--on" : ""}`}
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
    >
      <span className="switch__thumb" />
    </button>
  );
}

export function Stepper({
  value,
  min,
  max,
  step = 1,
  label,
  format,
  onChange,
  disabled = false,
}: {
  value: number;
  min: number;
  max: number;
  step?: number;
  label: string;
  format: (value: number) => string;
  onChange: (value: number) => void;
  disabled?: boolean;
}) {
  const decrease = Math.max(min, value - step);
  const increase = Math.min(max, value + step);
  return (
    <div className="stepper" aria-label={label}>
      <button
        className="stepper__btn"
        type="button"
        aria-label={`${label} −`}
        disabled={disabled || value <= min}
        onClick={() => onChange(decrease)}
      >
        <Minus />
      </button>
      <span className="stepper__value">{format(value)}</span>
      <button
        className="stepper__btn"
        type="button"
        aria-label={`${label} +`}
        disabled={disabled || value >= max}
        onClick={() => onChange(increase)}
      >
        <Plus />
      </button>
    </div>
  );
}

export type AlertTone = "warning" | "danger" | "info";

export function Alert({
  tone = "warning",
  icon,
  title,
  text,
  action,
  children,
}: {
  tone?: AlertTone;
  icon: ReactNode;
  title: string;
  text: string;
  action?: { label: string; onClick: () => void };
  children?: ReactNode;
}) {
  return (
    <div className={`alert alert--${tone}`}>
      <div className="alert__icon" aria-hidden="true">
        {icon}
      </div>
      <div className="alert__body">
        <div className="alert__title">{title}</div>
        <div className="alert__text">{text}</div>
        {action ? (
          <button
            className="alert__link"
            type="button"
            onClick={action.onClick}
          >
            {action.label}
          </button>
        ) : null}
        {children}
      </div>
    </div>
  );
}

export function LoadingScreen({ lang }: { lang: Lang }) {
  const t = dict(lang);
  return (
    <div className="loading-screen">
      <div className="loading-screen__mark" aria-hidden="true">
        <Flame />
      </div>
      <div className="loading-screen__text">{t.loading}</div>
    </div>
  );
}

export function HoursLabel(hours: number, lang: Lang): string {
  return fill(dict(lang).hoursValue, { hours });
}

export function PercentLabel(percent: number, lang: Lang): string {
  return fill(dict(lang).percentValue, { percent });
}
