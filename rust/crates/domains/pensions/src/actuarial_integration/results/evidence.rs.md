<!-- Evidence evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns evidence for Pensions. The pinned owner design declares `src/actuarial_integration/results/evidence.rs` at line 1237.

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 1237 specifies src/actuarial_integration/results/evidence.rs. Required behavior: Bind scenario, assumptions and actual observations to evidence revisions for independently reproducible results.

# Integration

~~~text
scoped scheme, payroll or qualified contribution evidence
   ↓
Evidence evidence boundary
   ↓
authorised member, fund reconciliation or independent accounting consumer
~~~

# Scalability

No semantic limit is imposed on claim or member counts, retained revisions or operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, effective and recorded cuts, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** An actuarial valuation receives observed 0% return, while another file has no observed return. Expected: Accept explicit 0 as actual; missing is not zero or expected. Assumption substitution is projected only and identified. At the evidence boundary, make the original observation incomplete while retaining the prior qualified record. Verify: PENSIONS-DESIGN.md line 1237 specifies src/actuarial_integration/results/evidence.rs. Compare source result, not an inferred write.
