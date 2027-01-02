# src/transaction/atomic_group.rs

## As built, 2027-01-01

A transaction owned by one Book applies all its entries or none. Entries in another Book's transaction are not made atomic with these by being sent together.

| Rule | Where it is tested |
| --- | --- |
| Half applied is refused and two books are not one group | `half_applied_is_refused_and_two_books_are_not_one_group` in this file |

## The design

<!-- Atomic Group owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `transaction/atomic_group` contract for durable outcome resolver. The pinned owner design declares `src/transaction/atomic_group.rs` at line 699.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require all member effects or none for a declared one-owner atomic transaction; cross-owner evidence cannot imply shared atomicity. Same original input can retry; a different effect set under the same operation cannot.

# Integration

~~~text
immutable original intent and effect/attempt records
   ↓
Atomic Group owner evidence
   ↓
durable outcome resolver
~~~

# Scalability

No semantic limit is imposed on eligible scoped transaction work. Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IdentityConflict, IncompleteReceipt, UnknownCommit. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: An adapter commits an effect set atomically but the reply is lost; retry uses original operation and then a changed payload under the same ID. Expected: Resolve the first using the same durable receipt and no extra journal. Reject changed payload; unknown outcome never triggers a new identity. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
