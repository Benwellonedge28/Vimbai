# Ownership

This file owns the Ledger Services `subsidiary_ledgers/views/mod` contract for scoped subledger or reconciliation reader. Its source destination, `rust/crates/kernel/ledger-services/src/subsidiary_ledgers/views/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 447; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose scope-specific projections without granting broad subledger browsing.

Require compatible cuts, recorded mapping and independent coverage on each side.

Reconciliation rule: Subsidiary view facade retains selected population and declared read basis rather than inferring aggregate coverage. Direct child contracts: `account_view.rs`, `dimension_view.rs`, `entity_view.rs`, `transaction_view.rs`.

# Integration

```text
subsidiary owner records and canonical control evidence
   ↓
rust/crates/kernel/ledger-services/src/subsidiary_ledgers/views/mod.rs
   ↓
scoped subledger or reconciliation reader
```

Logical typed contract: SubledgerRef, ScopedMapping, ControlCut, SubsidiaryCut, ExactAmounts. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped subsidiary ledgers work. Read partitions by stable relationship IDs and preserve missing/withheld partitions. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Read partitions by stable relationship IDs and preserve missing/withheld partitions. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownOpening, IncomparableCut, MappingMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SubledgerRef, ScopedMapping, ControlCut, SubsidiaryCut, ExactAmounts. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-04` (NotRun), exact verified owner master line 12354; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): View selects member S1 only; output S1 observations and explicit limited selection.

[LS96-04 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, use a complete relationship, then substitute an equal-valued different subsidiary or withhold one required partition. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
