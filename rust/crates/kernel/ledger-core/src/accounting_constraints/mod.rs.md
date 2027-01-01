# accounting_constraints/mod.rs

## As built, 2027-01-01

The accounting policy an entry was decided under. Accounting owns the policies; the kernel only carries the reference.

## The design

# Ownership

This file owns the Ledger Core `accounting_constraints/mod` contract for kernel posting constraints. Its source destination, `rust/crates/kernel/ledger-core/src/accounting_constraints/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 864; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose pure application of supplied accounting constraints; Accounting remains policy authority.

Core validates the supplied treatment, but does not originate accounting policy.

Reconciliation rule: The pure constraint surface retains rule reference and actual assessed observation separately without implying a business approval or committed effect. Direct child contracts: `account_constraints.rs`, `basis_constraints.rs`, `classification_constraints.rs`, `commitment_constraints.rs`, `consolidation_constraints.rs`, `constraint_set.rs`, `effective_period.rs`, `evaluation.rs`, `evidence.rs`, `fund_constraints.rs`, `measurement_constraints.rs`, `policy_reference.rs`, `policy_snapshot.rs`, `policy_version.rs`, `recognition_constraints.rs`, `statistical_constraints.rs`, `verification.rs`.

# Integration

```text
Accounting-owned policy evidence and exact source facts
   ↓
rust/crates/kernel/ledger-core/src/accounting_constraints/mod.rs
   ↓
kernel posting constraints
```

Logical typed contract: PolicyRef, EffectiveInterval, FactEdition, RequiredConstraint. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

Historical named case `LC98-06` (NotRun), exact verified owner master line 2531; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic record lists rule R edition V1 and assessment unavailable; return both attributes, not an approved accounting action.

[LC98-06 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, hold amounts constant but change governing policy edition or remove a required treatment reference. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
