# foundation/types.rs

## As built, 2027-01-01

`Figure` holds a figure as known (zero included), absent, withheld or unknown, and writes and reads each so none is taken for another;
text that is neither an amount nor one of the three words is refused, never read as zero. `Namespaced` pairs a name with the namespace it
was issued in, so two names that print the same in different namespaces are different.

| Rule | Where it is tested |
| --- | --- |
| Zero, absent, withheld and unknown stay four facts through writing and reading | `zero_absent_withheld_and_unknown_stay_four_different_facts` in this file |
| The same name in two namespaces is two names | `the_same_name_in_two_namespaces_is_two_names` in this file |

## The design

# Ownership

This file owns the Ledger Core `foundation/types` contract for ledger validation entry point. Its source destination, `rust/crates/kernel/ledger-core/src/foundation/types.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 346; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Preserve scoped typed identities and exact monetary values; distinguish optional evidence from a verified zero value.

Scope namespaces and qualified evidence are never inferred from an identifier's printable form.

Reconciliation rule: Exact decimal and scoped identity wrappers preserve absence independently of explicit zero.

# Integration

```text
owner-issued scope, typed IDs and evidence editions
   ↓
rust/crates/kernel/ledger-core/src/foundation/types.rs
   ↓
ledger validation entry point
```

Logical typed contract: Scope, OperationId, EffectId, Version, EvidenceRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped foundation work. Reject over-budget selections explicitly without losing required state. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Reject over-budget selections explicitly without losing required state. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidReference, UnsupportedVersion, EvidenceMissing. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with Scope, OperationId, EffectId, Version, EvidenceRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc98-01-local-src-foundation-types-rs

New local acceptance (NotRun): Round trip synthetic amount zero, absent amount, and identity A in namespaces N1 and N2; assert all retain distinct field semantics.

Historical reference LC98-01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC98-01 acceptance (historical unresolved reference) (NotRun). In this module, change the namespace while holding the printable value equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
