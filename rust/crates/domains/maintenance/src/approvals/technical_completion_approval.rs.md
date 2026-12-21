<!-- Maintenance technical completion approval contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `approvals::technical_completion_approval`, implemented at `src/approvals/technical_completion_approval.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Recognize verified technical completion independently of return-to-service. Current action-specific independent qualification cannot be replaced by a previous decision, label, or plan.

# Integration

~~~text
competent governing control owner
   ↓
Maintenance technical completion approval contract
   ↓
Maintenance protected transition qualification
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish AuthorityUnavailable / PrerequisiteBlocked. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `decision_id, work_scope, reviewed_edition, effective_interval`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

**Proposed; NotRun.** Record finished work, a successful inspection and a revoked release decision. Display technical completion, keep return-to-service blocked and require a current competent decision for the exact configuration. Verify the technical completion approval result tracks its own scoped evidence; an unavailable owner result stays unresolved.
