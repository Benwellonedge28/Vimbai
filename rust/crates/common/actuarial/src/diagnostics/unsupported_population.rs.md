<!-- Actuarial unsupported population contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the unsupported population contract in Actuarial `diagnostics`. Planned Rust target: `src/diagnostics/unsupported_population.rs`. See pinned Actuarial design at source line 1187. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require qualified aggregate cohort scope; no personal fallback. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified runtime calculation findings
   ↓
Actuarial unsupported population contract
   ↓
Actuarial quality review
~~~

# Scalability

No semantic limit is imposed on valid diagnostics records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned run version, partition/seed and qualified original input order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound calculation work, release partial state as explicit incomplete only; no business effects.

# Errors

Use typed BudgetExhausted / Cancelled / PrecisionLoss / NonConverged outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `diagnostic_ref`, `method_ref`, `scope`, `check`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Execution and result provenance (NotRun).** Run two seeded financial-only aggregate projection partitions with exact disjoint cohorts and compare serialized outputs with serial reference. Interrupt one run at a checkpoint; do not infer complete coverage. Resume exact version/seed or return NotReproducible. An execution receipt is a calculation result, never Accounting recognition, underwriting or a paid benefit. Verify the unsupported population result tracks its own scoped evidence; an unavailable owner result stays unresolved.
