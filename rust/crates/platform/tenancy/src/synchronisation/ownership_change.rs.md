# Ownership

This file owns the ownership change contract for Tenancy `synchronisation`. The planned target `src/synchronisation/ownership_change.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1213.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1213; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For ownership change, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

Reconciliation rule: An ownership change candidate retains historical ownership reference and proposed replacement separately, without treating sync observation as verified ownership.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
ownership change
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible ownership change work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture O1 has old owner A; sync proposal B lacks accepted change. Show old A current and B pending in the synthetic fixture; no access changes.

Apply [T04](../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
