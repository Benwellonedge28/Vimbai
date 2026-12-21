# Ownership

This file owns the consistency requirements contract for Tenancy `persistence`. The planned target `src/persistence/consistency_requirements.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1134.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1134; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For consistency requirements, bind the persistence record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: The read-side inventory of organisation and membership references checks their parent organisation identity and source edition separately rather than assuming consistent rows from equal counts.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
consistency requirements
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible consistency requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture two organisations and two memberships, one membership refers to absent O3. Report unmatched membership as unresolved despite the equal row counts.

Apply [T04](../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
