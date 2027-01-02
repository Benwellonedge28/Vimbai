<!-- View Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `ledger_views/view_reference` contract for authorized financial report consumer. The pinned owner design declares `src/ledger_views/view_reference.rs` at line 817.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind view identity, transform version, source cut and exact selection so later reads do not silently regrade earlier outputs. Requested view grade and actual returned grade remain distinct.

# Integration

~~~text
verified journal, exact balance and qualified source reads
   ↓
View Reference
   ↓
authorized financial report consumer
~~~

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

**Proposed; NotRun.** Given: A filtered account view returns exact debit USD 70 and credit USD 60, and a later adjustment has a prior effective date. Expected: Return USD 10 signed difference within selected scope only; never assert the full ledger is unbalanced. Earlier as-known edition remains unchanged. In this module, compare an authoritative whole-Book view with a filtered or later-restated view and assert separate labels and proof. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `view_reference.rs`. The ledger kernel's own types are reused rather than made again.
