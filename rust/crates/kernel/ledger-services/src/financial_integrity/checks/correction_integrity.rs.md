# Ownership

This file owns the Ledger Services `financial_integrity/checks/correction_integrity` contract for authorized integrity reviewer. Its source destination, `rust/crates/kernel/ledger-services/src/financial_integrity/checks/correction_integrity.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 573; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Verify original and corrective effects independently and reject cycles, duplicate application and missing required lineage.

Assurance follows mandatory checks and verified coverage, not a legacy ratio.

Reconciliation rule: Read-side correction-history finding retains original and successor relationship observations independently.

# Integration

```text
pinned check plan and qualified owner records
   ↓
rust/crates/kernel/ledger-services/src/financial_integrity/checks/correction_integrity.rs
   ↓
authorized integrity reviewer
```

Logical typed contract: PlanEdition, ScopedCut, RequiredChecks, CheckOutcome, ActualGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped financial integrity work. Checkpoint completed checks at bounded boundaries and stop dependent work when prerequisites are absent. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Checkpoint completed checks at bounded boundaries and stop dependent work when prerequisites are absent. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for EvidenceMissing, ScopeMismatch, PredicateFailed. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PlanEdition, ScopedCut, RequiredChecks, CheckOutcome, ActualGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-01` (NotRun), exact verified owner master line 12326; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Expected correction link C1→J1 and observed C1→J2 share amount; compare endpoint mismatch without altering either row.

[LS97-01 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, vary the specific evidence required by this predicate while keeping aggregate counts equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `correction_integrity.rs`. Tested by `a_loop_and_a_second_correction_are_found`. The ledger kernel's own types are reused rather than made again.
