# Ownership

This file owns the local membership resolution contract for Tenancy `offline_tenancy/operations`. The planned target `src/offline_tenancy/operations/local_membership_resolution.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1188.

Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1188; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For local membership resolution, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

Reconciliation rule: Local membership resolution reports the local record edition and last observed owner outcome as separate evidence, without claiming current access from cached membership.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
local membership resolution
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible local membership resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture local membership M active edition 4 but current read disposition unresolved. Return local historical state and no protected report fields.

Apply [T04](../../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
