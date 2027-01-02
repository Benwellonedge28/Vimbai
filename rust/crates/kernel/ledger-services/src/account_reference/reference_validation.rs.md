<!-- Ledger Services reference validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `account_reference/reference_validation` contract for scoped account or hierarchy reader. Its source destination, `rust/crates/kernel/ledger-services/src/account_reference/reference_validation.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Validate identifier namespace, chart, tenant, Book and revision before asking source owners to read. Treat labels as mutable presentation, never as stable identity or authority.

# Integration

~~~text
authoritative chart and effective relationship records
   ↓
Ledger Services reference validation
   ↓
scoped account or hierarchy reader
~~~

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

**Proposed; NotRun.** LS96-02 acceptance (NotRun). In this module, resolve the same account before and after a chart revision, then introduce a different namespace or invalid hierarchy and verify the applicable result. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LS96-02: Given: The revenue account is renamed and reparented. A prior report used an older chart edition and recorded that edition. Expected: Read old descriptors and hierarchy under their original IDs and edition; a request using a cross-chart parent is refused, not resolved by label.

## As built, 2027-01-01

Built in `reference_validation.rs`. Tested by `another_book_a_blank_number_and_a_future_edition_are_refused_before_reading`. The ledger kernel's own types are reused rather than made again.
