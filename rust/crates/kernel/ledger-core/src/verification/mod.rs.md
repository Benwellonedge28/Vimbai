# src/verification/mod.rs

## As built, 2027-01-01

Verifying a ledger: what was asked, what was checked and how much it covers.

## The design

# Ownership

This file owns the Ledger Core `verification/mod` contract for financial assurance consumer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/verification/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1626; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose pure result checks and compare qualified evidence, leaving evidence acquisition and mutation to owners.

A single verified artifact or predicate does not qualify whole-history or posting assurance.

Reconciliation rule: Verification facade summarizes observed predicates and actual coverage separately from requested grade without executing owner-side remediation. Direct child contracts: `assurance.rs`, `balance_verifier.rs`, `chain_verifier.rs`, `checkpoint_verifier.rs`, `completeness.rs`, `evidence_bundle_verifier.rs`, `invariant_verifier.rs`, `journal_verifier.rs`, `migration_verifier.rs`, `proof_verifier.rs`, `recovery_verifier.rs`, `report.rs`, `request.rs`, `reversal_verifier.rs`, `scope_verifier.rs`, `snapshot_verifier.rs`, `temporal_verifier.rs`, `transaction_verifier.rs`.

# Integration

```text
plan-bound authorized owner facts and immutable journal data
   ↓
rust/crates/kernel/ledger-core/src/verification/mod.rs
   ↓
financial assurance consumer
```

Logical typed contract: PlanEdition, ScopedEvidence, ActualGrade, Coverage, CheckStatus. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped verification work. Separate completed and missing checks, release acquired leases, and avoid partially qualified promotion. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Separate completed and missing checks, release acquired leases, and avoid partially qualified promotion. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompatibleEvidence, PredicateFailed, NotRun. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PlanEdition, ScopedEvidence, ActualGrade, Coverage, CheckStatus. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC99-10` (NotRun), exact verified owner master line 2511; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A report expects three checks but observes two passes and one unavailable; display two passes, unavailable and incomplete overall grade.

[LC99-10 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, leave a mandatory owner proof unavailable while other narrow checks pass. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
