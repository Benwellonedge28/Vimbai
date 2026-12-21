# Ownership

This file owns the association change contract for Tenancy `synchronisation`. The planned target `src/synchronisation/association_change.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1214.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1214; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For association change, bind the synchronisation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Association change metadata keeps the original Book-organisation pair and linked proposed revision distinct from current committed association state.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
association change
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible association change work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture B1 currently associated O1; provisional update references O2 and no acceptance. Display current O1 and proposed O2 separately with no membership change.

Apply [T04](../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
