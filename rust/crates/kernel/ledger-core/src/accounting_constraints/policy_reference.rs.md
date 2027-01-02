# accounting_constraints/policy_reference.rs

## As built, 2027-01-01

A reference to the accounting policy an entry was decided under: its name and edition. A reference says which policy was claimed; it is not evidence the policy allowed the entry, and the kernel never treats it as such.

| Rule | Where it is tested |
| --- | --- |
| Naming a policy does not make it verified | `naming_a_policy_does_not_make_it_verified` in this file |

## The design

<!-- Ledger Core policy reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `accounting_constraints/policy_reference` contract for kernel posting constraints. Its source destination, `rust/crates/kernel/ledger-core/src/accounting_constraints/policy_reference.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind policy issuer, scope and exact revision; convenience names do not identify governing rules. Core validates the supplied treatment, but does not originate accounting policy.

# Integration

~~~text
Accounting-owned policy evidence and exact source facts
   ↓
Ledger Core policy reference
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
