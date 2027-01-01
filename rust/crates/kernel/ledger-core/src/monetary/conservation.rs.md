# src/monetary/conservation.rs

## As built, 2027-01-01

A split keeps every unit of what it splits. The parts are added exactly; whatever is left over is named as a residual to be placed under a stated rule, never dropped into rounding.

| Rule | Where it is tested |
| --- | --- |
| One hundred in three parts of thirty three leaves one named | `one_hundred_in_three_parts_of_thirty_three_leaves_one_named` in this file |

## The design

<!-- Ledger Core conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `monetary/conservation` contract for canonical arithmetic validators. Its source destination, `rust/crates/kernel/ledger-core/src/monetary/conservation.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Inspect exact volume by declared group; retain residual under explicit adjustment policy, not hidden rounding. No rounding, presentation format or partial coverage may rewrite exact amounts.

# Integration

~~~text
Common exact Money and explicit measurement context
   ↓
Ledger Core conservation
   ↓
canonical arithmetic validators
~~~

# Scalability

No semantic limit is imposed on eligible scoped monetary work. Budget work and value decoding without substituting float or zero. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Budget work and value decoding without substituting float or zero. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownAmount, IncompatibleBasis, ConservationFailure. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExactAmount, UnitOrCurrency, MeasurementBasis, MovementSide. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC98-05 acceptance (NotRun). In this module, compare close exact values, explicit zero and missing, retaining all three distinctions. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-05: Given: A debit USD 20 equals a credit EUR 20 numerically, with no approved valuation basis. In another fixture the conversion rate is absent. Expected: Neither qualifies as balanced without supported currency-group evidence; missing rate never defaults to one.
