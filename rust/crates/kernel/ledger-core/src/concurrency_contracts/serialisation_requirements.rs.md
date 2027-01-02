# src/concurrency_contracts/serialisation_requirements.rs

## As built, 2027-01-01

Changes that touch the same record must be ordered one after the other; changes to different records may run together. The kernel states which pairs need ordering; the store enforces it.

| Rule | Where it is tested |
| --- | --- |
| Two postings to one book tip are ordered and two books are not | `two_postings_to_one_book_tip_are_ordered_and_two_books_are_not` in this file |

## The design

<!-- Serialisation Requirements owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `concurrency_contracts/serialisation_requirements` contract for atomic posting or reversal executor. The pinned owner design declares `src/concurrency_contracts/serialisation_requirements.rs` at line 1223.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require ordering that preserves state-dependent predicates and explicit conflict on incompatible concurrent changes. Pure validation describes the required concurrent behavior; adapters actually enforce it.

# Integration

~~~text
expected owner state and adapter transaction evidence
   ↓
Serialisation Requirements owner evidence
   ↓
atomic posting or reversal executor
~~~

# Scalability

No semantic limit is imposed on eligible scoped concurrency contracts work. Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleState, FenceMismatch, Conflict. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Two writers prepare the same full reversal against the same original and both validations locally pass. Expected: Exactly one durable reversal is accepted for that scope. Winner is proven by independent adapter readback; losing or unknown attempt cannot rewrite the original. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
