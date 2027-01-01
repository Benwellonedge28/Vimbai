# Ownership

This file owns the Ledger Services `principles/templates/mod` contract for authorized reference or journal preparer. Its source destination, `rust/crates/kernel/ledger-services/src/principles/templates/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 296; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose versioned template composition; never activate a template by importing or rendering it.

Advisory templates and arithmetic validation do not imply approval, posting or settlement.

Reconciliation rule: Template catalogue and preview facade preserve versioned references and missing parameter metadata independently. Direct child contracts: `catalogue.rs`, `parameters.rs`, `reference.rs`, `rendering.rs`, `validation.rs`, `version.rs`.

# Integration

```text
versioned authoritative policy, Core predicates and exact typed values
   ↓
rust/crates/kernel/ledger-services/src/principles/templates/mod.rs
   ↓
authorized reference or journal preparer
```

Logical typed contract: RuleEdition, TypedDraft, ExactMoney, ValidationGrade, EvidenceReference. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped principles work. Bound advisory expansion while preserving exact values; no automatic approval or effects. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound advisory expansion while preserving exact values; no automatic approval or effects. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedType, MissingParameter, AmbiguousSuggestion. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with RuleEdition, TypedDraft, ExactMoney, ValidationGrade, EvidenceReference. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-10` (NotRun), exact verified owner master line 12344; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Fixture template T at revision 1 has missing parameter A; show revision 1 and A unresolved, no issued record.

[LS97-10 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, compare a balanced illustrative draft with missing required classification, and assert no effect occurs. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
