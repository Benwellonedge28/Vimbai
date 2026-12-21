<!-- Maintenance asset derecognition reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `replacements::asset_derecognition_reference`, implemented at `src/replacements/asset_derecognition_reference.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Link an authoritative Accounting outcome, never derecognize from component removal. Technical completion, accepted handover, asset accounting and authority to operate are separate.

# Integration

~~~text
competent project and equipment evidence owners
   ↓
Maintenance asset derecognition reference contract
   ↓
Maintenance scoped readiness and handover view
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ConfigurationConflict / ReleasePending. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `equipment_id, configuration_edition, work_scope, owner_evidence`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

**Proposed; NotRun.** Record removal, accepted replacement and competent technical completion. Keep release pending when asset owner or safety outcome is missing. A technical withdrawal is not financial disposal. Verify the asset derecognition reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
