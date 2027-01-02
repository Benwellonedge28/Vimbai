<!-- Projection Integrity; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `financial_integrity/checks/projection_integrity` contract for authorized integrity reviewer. The pinned owner design declares `src/financial_integrity/checks/projection_integrity.rs` at line 577.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Compare proven contiguous source coverage, generation and exact totals before calling a materialization current. Assurance follows mandatory checks and verified coverage, not a legacy ratio.

# Integration

~~~text
pinned check plan and qualified owner records
   ↓
Projection Integrity
   ↓
authorized integrity reviewer
~~~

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

**Proposed; NotRun.** Given: All legacy recorded checks appear to pass, but a mandatory independent source-range check was not run. Expected: Preserve the legacy pass rate; the qualified result reports NotRun and cannot certify completeness or posting. In this module, vary the specific evidence required by this predicate while keeping aggregate counts equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `projection_integrity.rs`. The ledger kernel's own types are reused rather than made again.
