# Ownership

This file owns the uniform deaths contract in Actuarial `survival`. Planned Rust target: `src/survival/uniform_deaths.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 506. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../ACTUARIAL-DESIGN.md) at source line 518; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use declared approved interpolation as financial approximation, not empirical inference. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: A supplied financial interpolation convention is explicitly marked approximate and versioned, without empirical inference.

# Integration

```text
Approved aggregate probability tables
   ↓
uniform deaths
   ↓
Contingent financial factors
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid survival records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `cohort_ref`, `interval`, `probability`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): An opaque finance table record uses approximation tag U under version V1; compare exact-tagged record E of equal value, preserve different tags.

See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
