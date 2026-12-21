# Ownership

This file owns the proposed `business_case/financial_appraisal/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/business_case/financial_appraisal/mod.rs`.

Exact owner placement: `src/business_case/financial_appraisal/mod.rs`, pinned master line 779.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. A recommendation cannot act as spend permission.

# Invariants

Expose authoritative appraisal references, never a second financial calculation engine. A recommendation cannot act as spend permission.

Appraisal compares compatible exact forecast scenarios, not observed or posted results.

# Integration

```text
sponsor and independent appraisal owners
   ↓
business_case/financial_appraisal/mod.rs
   ↓
project governing authority
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least IncomparableAlternatives / ReviewRequired. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `case_id, assumption_set, appraisal_ref, cutoff, decision_revision` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific proposed acceptance (NotRun): Base USD50 and alternative USD70 share basis; other USD70 from a different currency is incomparable, not equal advantage.

Original acceptance context: See [R03](../../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r03). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
