# Ownership

This file owns the Ledger Services `principles/mod` contract for authorized reference or journal preparer. Its source destination, `rust/crates/kernel/ledger-services/src/principles/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 287; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose advisory accounting reference and Core validation, not posting or policy publication.

Advisory templates and arithmetic validation do not imply approval, posting or settlement.

Reconciliation rule: Reference and advisory facade retains framework source edition and draft candidate status independently of any applied accounting outcome. Direct child contracts: `account_rules.rs`, `account_types.rs`, `accounting_equation.rs`, `catalogue.rs`, `normal_balance.rs`, `reference_examples.rs`, `validation_response.rs`, `validation_service.rs`.

# Integration

```text
versioned authoritative policy, Core predicates and exact typed values
   ↓
rust/crates/kernel/ledger-services/src/principles/mod.rs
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

Historical named case `LS97-10` (NotRun), exact verified owner master line 12344; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A reference template preview exists but one input classification missing; display template edition and unresolved draft.

[LS97-10 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, compare a balanced illustrative draft with missing required classification, and assert no effect occurs. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `a_template_with_an_input_missing_is_a_draft_that_says_what_is_missing`. The ledger kernel's own types are reused rather than made again.
