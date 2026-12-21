# Ownership

This file owns the diagnostics module surface contract in Actuarial `diagnostics`. Planned Rust target: `src/diagnostics/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 1194. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `convergence_failure`, `diagnostic`, `extrapolation_warning`, `insufficient_exposure`, `invalid_probability`, `invalid_transition`, `missing_assumption`, `missing_table`, `model_instability`, `model_mismatch`, `precision_loss`, `stale_dataset`, `unsupported_population`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Qualified runtime calculation findings
   ↓
diagnostics module surface
   ↓
Actuarial quality review
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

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

See [D144-G](../../ACTUARIAL-ACCEPTANCE-144.md#d144-g) (NotRun). Compare seeded versions and both complete and interrupted results, preserving original replay identity. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L1194) declares this planned module, not an active implementation. Extend [D144-G](../../ACTUARIAL-ACCEPTANCE-144.md#d144-g) using isolated synthetic fixtures only.

After only one of two required seeded partitions completes, report partial coverage and original model/seed. The diagnostic cannot claim a completed numerical estimate.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
