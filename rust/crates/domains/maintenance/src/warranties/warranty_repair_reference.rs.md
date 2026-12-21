<!-- Maintenance warranty repair reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `warranties::warranty_repair_reference`, implemented at `src/warranties/warranty_repair_reference.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Keep provider-authorized work and qualified verified closure separate from payment. An estimate, completed service, accepted delivery and financial result are independently governed.

# Integration

~~~text
qualified contract and service owners
   ↓
Maintenance warranty repair reference contract
   ↓
Maintenance contractor evidence and receiving owner view
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish AgreementUnresolved / AcceptancePending. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `service_id, scope, governing_agreement, owner_receipt`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

**Proposed; NotRun.** Contractor claims 10 completed items, independent review accepts 7. Keep scope and pending balance separate; an invoice reference alone does not imply three additional acceptances or settlement. Verify the warranty repair reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
