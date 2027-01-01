# foundation/versions.rs

## As built, 2027-01-01

`SchemaVersion`, `StateEdition` and `PolicyEdition` are separate types, so one is never compared with another; `Versions` carries the
three for one record, with the policy optional and restored as missing. `SUPPORTED_FORMATS` lists the integrity formats this build
verifies, and `supported_contract` refuses any contract version but this build's.

| Rule | Where it is tested |
| --- | --- |
| A missing policy is restored missing, not as the schema's or the state's number | `a_missing_policy_is_restored_missing_and_not_as_another_number` in this file |
| An unknown contract or integrity version is refused | `an_unknown_contract_or_integrity_version_is_refused` in this file |

## The design

# Ownership

This file owns the Ledger Core `foundation/versions` contract for ledger validation entry point. Its source destination, `rust/crates/kernel/ledger-core/src/foundation/versions.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 349; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Carry separate schema, state and policy versions with only namespace-appropriate comparison semantics.

Scope namespaces and qualified evidence are never inferred from an identifier's printable form.

Reconciliation rule: State edition, schema edition and policy edition have independent fields and comparison scope.

# Integration

```text
owner-issued scope, typed IDs and evidence editions
   ↓
rust/crates/kernel/ledger-core/src/foundation/versions.rs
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

## lc98-01-local-src-foundation-versions-rs

New local acceptance (NotRun): A record has schema v1 and state v2 with policy absent; serialize and restore all without defaulting policy to v1 or v2.

Historical reference LC98-01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC98-01 acceptance (historical unresolved reference) (NotRun). In this module, change the namespace while holding the printable value equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
