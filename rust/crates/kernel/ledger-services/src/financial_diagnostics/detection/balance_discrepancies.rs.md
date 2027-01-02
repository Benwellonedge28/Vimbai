<!-- Balance Discrepancies; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `financial_diagnostics/detection/balance_discrepancies` contract for authorized reviewer or Audit consumer. The pinned owner design declares `src/financial_diagnostics/detection/balance_discrepancies.rs` at line 941.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Compute a signed residual only for compatible currency and basis and give exact operands to the reviewer. A finding neither mutates accounting state nor authorizes a correction.

# Integration

~~~text
qualified read evidence and registered diagnostic predicates
   ↓
Balance Discrepancies
   ↓
authorized reviewer or Audit consumer
~~~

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

**Proposed; NotRun.** Given: Two EUR postings with different effect IDs reference the same operation and a third incoming row repeats one identical effect ID. Expected: Detect the two durable effects as a possible duplicate-operation discrepancy, not the retry delivery. No automatic reversal or deletion. In this module, contrast independent exact evidence with a missing or withheld input, ensuring no remediation is executed. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `balance_discrepancies.rs`. The ledger kernel's own types are reused rather than made again.
