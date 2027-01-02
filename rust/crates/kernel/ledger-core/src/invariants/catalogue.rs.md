# src/invariants/catalogue.rs

## As built, 2027-01-01

Which checks each kind of effect must pass, by name, so a kind cannot quietly skip one. A reversal passes every check an entry does, and the mirror check besides.

| Rule | Where it is tested |
| --- | --- |
| A reversal is held to every check an entry is and more | `a_reversal_is_held_to_every_check_an_entry_is_and_more` in this file |

## The design

<!-- Ledger Core catalogue; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `invariants/catalogue` contract for kernel validation engine. Its source destination, `rust/crates/kernel/ledger-core/src/invariants/catalogue.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Version required predicate sets by effect class and declared policy, preserving historical verification applicability. Mandatory predicates are independent and each controls only its asserted property.

# Integration

~~~text
versioned declared effect and exact financial inputs
   ↓
Ledger Core catalogue
   ↓
kernel validation engine
~~~

# Scalability

No semantic limit is imposed on eligible scoped invariants work. Short-circuit only when resulting check coverage is reported accurately. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Short-circuit only when resulting check coverage is reported accurately. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for RequiredCheckNotRun, Violation, Indeterminate. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with InvariantId, RequiredSet, CheckedInputs, PredicateOutcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC98-02 acceptance (NotRun). In this module, supply balanced amounts with one unmet or indeterminate required predicate. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-02: Given: Debit 123456789012345678901.550001 and credit 123456789012345678901.550002 have the same rounded display. A second fixture has a line with nonzero debit and credit. Expected: Exact validation rejects the residual of 0.000001. The malformed fixture reports structure and must not certify full totals.
