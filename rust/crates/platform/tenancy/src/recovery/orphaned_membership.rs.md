# Ownership

This file owns the orphaned membership contract for Tenancy `recovery`. The planned target `src/recovery/orphaned_membership.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1282.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1282; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For orphaned membership, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

Reconciliation rule: Orphaned membership diagnostic links exact historical membership and missing parent organisation reference independently of current permission or deletion.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
orphaned membership
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible orphaned membership work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock M1 refers missing O3, O1 present. Report unmatched M1/O3 evidence in authorised review, no automatic reassignment or deletion.

Apply [T04](../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
