# Ownership

This file owns the binomial coefficient contract for Statistics `combinatorics`. Planned Rust target `src/combinatorics/binomial_coefficient.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 606; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Count admissible nonnegative statistical combinations and handle k beyond n explicitly. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Classroom and statistical likelihood inputs
   ↓
binomial coefficient
   ↓
Exact counting helpers
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate combinatorics data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by dataset edition, approved weighting/rank rule and stable observation tie order. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use approved statistical numerical libraries, bounded streaming reductions, and no lossy or unsupported fallback.

# Errors

Use typed EmptySample / UndefinedMoment / InvalidParameter / InsufficientCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `operation`, `n`, `k`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-B](../../STATISTICS-ACCEPTANCE-146.md#d146-b) (NotRun) at this module boundary. Compare exact finite test values, invalid domain and missing data without promoting defaults. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L606) declares this planned module, not an active implementation. Extend [D146-B](../../STATISTICS-ACCEPTANCE-146.md#d146-b) using isolated synthetic fixtures only.

Verify exact count choose five two = 10 and choose five three = 10. Explicit out-of-domain input is rejected rather than converted to an approximate count.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
