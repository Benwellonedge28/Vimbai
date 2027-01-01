# src/dimensions/dimension_set.rs

## As built, 2027-01-01

All the checks a line's dimensions must pass against its schema, in one place: allowed values, how many, combinations and, for a posting, the required ones.

| Rule | Where it is tested |
| --- | --- |
| A draft may lack a required dimension and a posting may not | `a_draft_may_lack_a_required_dimension_and_a_posting_may_not` in this file |

## The design

<!-- Ledger Core dimension set; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `dimensions/dimension_set` contract for posting line validator. Its source destination, `rust/crates/kernel/ledger-core/src/dimensions/dimension_set.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Represent complete expected keys and explicit unassigned status separately from missing or withheld. Required assignments and allowed combinations must be proven against the declared schema.

# Integration

~~~text
versioned dimension definitions and scoped assignments
   ↓
Ledger Core dimension set
   ↓
posting line validator
~~~

# Scalability

No semantic limit is imposed on eligible scoped dimensions work. Batch checking of assignments must preserve multiplicity, ownership and scope. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Batch checking of assignments must preserve multiplicity, ownership and scope. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingAssignment, WrongScope, InvalidCombination. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DimensionId, SchemaEdition, ScopedAssignment, RequiredSet. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC98-06 acceptance (NotRun). In this module, supply identical labels from a different scope or omit a required assignment. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-06: Given: Amounts balance but the Book requires project dimension and owner policy revision for this effect. The requested line supplies only a similarly named dimension from another scope. Expected: Reject protected intent as wrong-scope/missing evidence; draft can retain unresolved original input.
