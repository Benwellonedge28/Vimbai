# src/monetary/comparison.rs

## As built, 2027-01-01

Comparing two amounts: only in the same money. Across monies there is no difference to speak of, so none is given.

| Rule | Where it is tested |
| --- | --- |
| Amounts in two monies have no order and no difference | `amounts_in_two_monies_have_no_order_and_no_difference` in this file |

## The design

<!-- Ledger Core comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `monetary/comparison` contract for canonical arithmetic validators. Its source destination, `rust/crates/kernel/ledger-core/src/monetary/comparison.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Only compare values with compatible unit and recognized basis; currency mismatch leaves residual undefined. No rounding, presentation format or partial coverage may rewrite exact amounts.

# Integration

~~~text
Common exact Money and explicit measurement context
   ↓
Ledger Core comparison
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
