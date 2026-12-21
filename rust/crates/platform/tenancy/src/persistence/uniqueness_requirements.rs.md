# Ownership

This file owns the uniqueness requirements contract for Tenancy `persistence`. The planned target `src/persistence/uniqueness_requirements.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1130.


Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1130; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For uniqueness requirements, bind the persistence record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Membership uniqueness scope distinguishes organisation and member IDs from display label, preserving historical associations rather than collapsing equal names.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
uniqueness requirements
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible uniqueness requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two distinct members called Alex in O1 retain distinct M1/M2, and same member ID in O2 is a separate organisation association.

Apply [T04](../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
