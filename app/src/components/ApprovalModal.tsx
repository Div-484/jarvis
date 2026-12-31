import { ShieldAlert } from "lucide-react";
import type { PendingApproval } from "../types";

interface ApprovalModalProps {
  approval: PendingApproval;
  onDecision: (approved: boolean) => void;
}

export function ApprovalModal({ approval, onDecision }: ApprovalModalProps) {
  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="approval-title"
    >
      <div className="modal-card">
        <div className="modal-head">
          <ShieldAlert size={20} className="accent-warn" aria-hidden="true" />
          <h2 id="approval-title">Action Approval Required</h2>
        </div>
        <p className="muted">
          Permission level: <strong className="pill warn">{approval.permission}</strong>
          {" · "}Tool: <strong>{approval.tool_name}</strong>
          {" · "}Source: <strong>{approval.source}</strong>
        </p>
        <pre className="code-box">{JSON.stringify(approval.args, null, 2)}</pre>
        <p className="small muted">
          Destructive actions cannot be approved by voice alone. Review exact parameters before confirming.
        </p>
        <div className="modal-actions">
          <button type="button" className="btn btn-ghost" onClick={() => onDecision(false)}>
            Deny
          </button>
          <button type="button" className="btn btn-primary" onClick={() => onDecision(true)}>
            Approve Once
          </button>
        </div>
      </div>
    </div>
  );
}
