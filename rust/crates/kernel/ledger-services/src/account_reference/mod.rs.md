# Ownership

This file owns the Ledger Services `account_reference/mod` contract for scoped account or hierarchy reader. Its source destination, `rust/crates/kernel/ledger-services/src/account_reference/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 268; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Export read-only reference types without introducing a second chart registry or moving existing accounts.

Treat labels as mutable presentation, never as stable identity or authority.

Reconciliation rule: Reference surface preserves scoped stable account identities and does not resolve by display label alone. Direct child contracts: `classification.rs`, `control_reference.rs`, `descriptor.rs`, `effective_assignment.rs`, `hierarchy_reference.rs`, `historical_descriptor.rs`, `lookup.rs`, `normal_balance.rs`, `parent_reference.rs`, `reference_validation.rs`, `status.rs`, `subsidiary_reference.rs`.

# Integration

```text
authoritative chart and effective relationship records
   ↓
rust/crates/kernel/ledger-services/src/account_reference/mod.rs
   ↓
scoped account or hierarchy reader
```

Logical typed contract: ScopedAccountId, ChartEdition, EffectiveWindow, ClassificationRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped account reference work. Read ancestors incrementally with checked visited identities and bounded resources. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Read ancestors incrementally with checked visited identities and bounded resources. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongChart, MissingVersion, InvalidHierarchy. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ScopedAccountId, ChartEdition, EffectiveWindow, ClassificationRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-02` (NotRun), exact verified owner master line 12350; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two account references share caption Cash but source IDs differ; return both distinct references with their source editions.

[LS96-02 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, resolve the same account before and after a chart revision, then introduce a different namespace or invalid hierarchy and verify the applicable result. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `two_accounts_called_cash_are_two_references_with_their_editions`. The ledger kernel's own types are reused rather than made again.
