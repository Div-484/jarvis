import type { OrbState } from "../types";

interface OrbProps {
  state: OrbState;
  compact?: boolean;
}

const LABELS: Record<OrbState, string> = {
  idle: "Idle — Ready",
  listening: "Listening",
  thinking: "Thinking",
  speaking: "Speaking",
};

export function Orb({ state, compact = false }: OrbProps) {
  return (
    <div
      className={`orb-wrap ${compact ? "orb-compact" : ""}`}
      role="status"
      aria-live="polite"
      aria-label={`Assistant state: ${LABELS[state]}`}
    >
      <div className={`orb orb-${state}`}>
        <div className="orb-ring orb-ring-outer" />
        <div className="orb-ring orb-ring-inner" />
        <div className="orb-core" />
      </div>
      {!compact && <span className="orb-label">{LABELS[state]}</span>}
    </div>
  );
}
