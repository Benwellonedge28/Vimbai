# Ownership

This file owns the semi markov reference contract in Actuarial `transitions`. Planned Rust target: `src/transitions/semi_markov_reference.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 564. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Preserve approved duration basis and supplied aggregate outputs. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Preserve the exact owner-approved duration conditioning and starting state in a financial cohort reference. Do not substitute calendar-period-only estimates for duration-conditioned results.

# Integration

```text
Approved aggregate financial-state probabilities
   ↓
semi markov reference
   ↓
Actuarial state projections
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid transitions records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `states`, `cohort_ref`, `period`, `matrix_ref`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Resolve financial state Open at duration 3 months against a model revision supporting durations 1 and 3. Present an otherwise identical result scoped to duration 1 and require basis mismatch even if the reported probability is equal.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
