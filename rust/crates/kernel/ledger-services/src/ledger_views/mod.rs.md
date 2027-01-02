# Ownership

This file owns the Ledger Services `ledger_views/mod` contract for authorized financial report consumer. Its source destination, `rust/crates/kernel/ledger-services/src/ledger_views/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 816; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose stable query-derived views without treating a derived result as canonical ledger authority.

Requested view grade and actual returned grade remain distinct.

Reconciliation rule: View facade retains distinct member selections, provenance and completeness grade. Direct child contracts: `account_statement_view.rs`, `balance_view.rs`, `comparative_view.rs`, `completeness.rs`, `currency_view.rs`, `dimension_view.rs`, `general_ledger_view.rs`, `historical_view.rs`, `integrity_view.rs`, `journal_view.rs`, `movement_view.rs`, `provenance_view.rs`, `reconciliation_view.rs`, `subsidiary_view.rs`, `trial_balance_view.rs`, `view_definition.rs`, `view_reference.rs`, `view_request.rs`, `view_result.rs`.

# Integration

```text
verified journal, exact balance and qualified source reads
   ↓
rust/crates/kernel/ledger-services/src/ledger_views/mod.rs
   ↓
authorized financial report consumer
```

Logical typed contract: ViewDefinition, SourceCut, Selection, ExactEvidence, ActualGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped ledger views work. Materialize bounded slices without losing source IDs, currency or validity of the cut. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Materialize bounded slices without losing source IDs, currency or validity of the cut. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidSelection, UnqualifiedProjection, MissingBasis. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ViewDefinition, SourceCut, Selection, ExactEvidence, ActualGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-05` (NotRun), exact verified owner master line 12356; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic view requests use same format but different scope selections; results remain separate with coverage tags.

[LS96-05 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, compare an authoritative whole-Book view with a filtered or later-restated view and assert separate labels and proof. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
