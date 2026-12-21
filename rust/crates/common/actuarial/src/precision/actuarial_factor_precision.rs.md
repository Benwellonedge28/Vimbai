<!-- Actuarial actuarial factor precision contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial factor precision contract in Actuarial `precision`. Planned Rust target: `src/precision/actuarial_factor_precision.rs`. See pinned Actuarial design at source line 1015. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Set working and output precision separately with qualified bounds. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Approved numeric and output policies
   ↓
Actuarial actuarial factor precision contract
   ↓
Qualified actuarial numeric values
~~~

# Scalability

No semantic limit is imposed on valid precision records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned run version, partition/seed and qualified original input order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound calculation work, release partial state as explicit incomplete only; no business effects.

# Errors

Use typed BudgetExhausted / Cancelled / PrecisionLoss / NonConverged outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `policy_ref`, `scale`, `uncertainty`, `working_precision`, `rounding`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Execution and result provenance (NotRun).** Run two seeded financial-only aggregate projection partitions with exact disjoint cohorts and compare serialized outputs with serial reference. Interrupt one run at a checkpoint; do not infer complete coverage. Resume exact version/seed or return NotReproducible. An execution receipt is a calculation result, never Accounting recognition, underwriting or a paid benefit. Verify the actuarial factor precision result tracks its own scoped evidence; an unavailable owner result stays unresolved.
