# Ownership

This file owns the retention requirements contract for Maintenance `compliance`. The planned target `src/compliance/retention_requirements.rs` appears in the [pinned master](../../MAINTENANCE-DESIGN.md) at source line 3217.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Transport success or offline copy does not release assets or issue alerts to unauthorized recipients. Compliance completion requires its own evidence; preserve local pending changes. For retention requirements, carry compliance data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Retention rules for service-order evidence retain governing rule edition and scoped record identity; archived copies cannot be mistaken for current authorization.

# Integration

```text
verified work stage and explicit access
   ↓
retention requirements
   ↓
authorized maintenance handoffs and notifications
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible retention requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `PostingUnknown`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `asset_scope`, `event_id`, `approval_ref`, `owner_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Office-service order stored under retention edition 1 is retrieved by an authorized auditor after edition 2 activates; original edition and digest remain intact, with no inferred permissions.

Apply [M03](../../MAINTENANCE-ACCEPTANCE-176.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
