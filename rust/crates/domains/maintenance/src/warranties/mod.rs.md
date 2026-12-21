# Ownership

This file owns the planned Maintenance record and eligibility contract for `warranties::mod`, implemented at `src/warranties/mod.rs` only after applicable gates are qualified.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1590; no source implementation or execution is asserted.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose warranty evidence without issuing claims or payments. An estimate, completed service, accepted delivery and financial result are independently governed.

Compose coverage_reference, eligibility_evidence and warranty_claim_reference without inferring a covered claim from a matching furniture label or service invoice. Planned direct child contracts: `coverage_reference`, `eligibility_evidence`, `maintenance_compliance_evidence`, `reconciliation`, `warranty_claim_reference`, `warranty_condition`, `warranty_expiry`, `warranty_reference`, `warranty_repair_reference`.

# Integration

```text
qualified contract and service owners
   ↓
warranties::mod
   ↓
Maintenance contractor evidence and receiving owner view
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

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

File-specific proposed acceptance (NotRun): Chair C1 and C2 share label, but manufacturer warranty applies only to C1; C2 returns unresolved eligibility rather than C1's coverage.

See [E04](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e04). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
