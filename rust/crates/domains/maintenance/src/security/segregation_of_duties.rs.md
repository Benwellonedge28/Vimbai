# Ownership

This file owns the segregation of duties contract for Maintenance `security`. The planned target `src/security/segregation_of_duties.rs` appears in the [pinned master](../../MAINTENANCE-DESIGN.md) at source line 3172.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:3172](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3172).

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Transport success or offline copy does not release assets or issue alerts to unauthorized recipients. Compliance completion requires its own evidence; preserve local pending changes. For segregation of duties, carry security data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Record distinct externally supplied work preparation/review metadata references without assigning personnel or evaluating roles and authority.

# Integration

```text
verified work stage and explicit access
   ↓
segregation of duties
   ↓
authorized maintenance handoffs and notifications
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible segregation of duties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `PostingUnknown`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `asset_scope`, `event_id`, `approval_ref`, `owner_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M03](../../MAINTENANCE-ACCEPTANCE-176.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture office furniture note W has preparer record P but independent review reference missing. Reader returns P metadata and review pending, no approval.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-ACCEPTANCE-176.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
