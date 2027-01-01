# src/accounting_constraints/consolidation_constraints.rs

## As built, 2027-01-01

A consolidation adjustment belongs to the group's own Book. It never writes into the Book of an entity in the group, whose figures stay as that entity recorded them.

| Rule | Where it is tested |
| --- | --- |
| An adjustment goes in the group book and never an entity book | `an_adjustment_goes_in_the_group_book_and_never_an_entity_book` in this file |

## The design

<!-- Ledger Core consolidation constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `accounting_constraints/consolidation_constraints` contract for kernel posting constraints. Its source destination, `rust/crates/kernel/ledger-core/src/accounting_constraints/consolidation_constraints.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind scoped consolidation adjustments without mutating independent entity Books. Core validates the supplied treatment, but does not originate accounting policy.

# Integration

~~~text
Accounting-owned policy evidence and exact source facts
   ↓
Ledger Core consolidation constraints
   ↓
kernel posting constraints
~~~

# Scalability

No semantic limit is imposed on eligible scoped accounting constraints work. Use one immutable policy snapshot with bounded composition and explicit incomplete evaluation. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use one immutable policy snapshot with bounded composition and explicit incomplete evaluation. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedPolicy, MissingDecision, IneligibleAccount. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PolicyRef, EffectiveInterval, FactEdition, RequiredConstraint. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC98-06 acceptance (NotRun). In this module, hold amounts constant but change governing policy edition or remove a required treatment reference. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-06: Given: Amounts balance but the Book requires project dimension and owner policy revision for this effect. The requested line supplies only a similarly named dimension from another scope. Expected: Reject protected intent as wrong-scope/missing evidence; draft can retain unresolved original input.
