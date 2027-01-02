# Ownership

This file owns the Ledger Services `financial_diagnostics/detection/mod` contract for authorized reviewer or Audit consumer. Its source destination, `rust/crates/kernel/ledger-services/src/financial_diagnostics/detection/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 937; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Compose versioned detectors as read-only rules on qualified evidence, with dependency failures explicit.

A finding neither mutates accounting state nor authorizes a correction.

Reconciliation rule: Read-only detector composition retains finding identity and dependency availability separately for each named member. Direct child contracts: `balance_discrepancies.rs`, `correction_anomalies.rs`, `duplicate_movements.rs`, `incomplete_history.rs`, `missing_references.rs`, `orphaned_records.rs`, `sequence_anomalies.rs`, `stale_projections.rs`.

# Integration

```text
qualified read evidence and registered diagnostic predicates
   ↓
rust/crates/kernel/ledger-services/src/financial_diagnostics/detection/mod.rs
   ↓
authorized reviewer or Audit consumer
```

Logical typed contract: DiagnosticPlan, FindingId, ComparedEvidence, CauseGrade, Coverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped financial diagnostics work. Bound fanout, deduplicate evidence references and return partial coverage explicitly. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound fanout, deduplicate evidence references and return partial coverage explicitly. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Indeterminate, EvidenceMismatch, IncompleteRun. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DiagnosticPlan, FindingId, ComparedEvidence, CauseGrade, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-07` (NotRun), exact verified owner master line 12360; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): One detector observation available and another source unavailable; return separate findings and incomplete overall grade.

[LS96-07 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, contrast independent exact evidence with a missing or withheld input, ensuring no remediation is executed. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `an_unbalanced_entry_and_a_repeated_movement_are_found_and_missing_evidence_is_said`. The ledger kernel's own types are reused rather than made again.
