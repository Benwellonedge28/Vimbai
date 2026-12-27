# conversion/evidence/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A record keeps the figure as it was given and `reference` of its unit, with editions; see `derived/compound_unit.rs`. The conversion can be repeated from them at any time.

<!-- Src Conversion Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `context_reference.rs`, `conversion_trace.rs`, `factor_reference.rs`, `precision_evidence.rs`, `reproducibility.rs`. The pinned owner design declares `src/conversion/evidence/mod.rs` at line 682.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Capture each rule edge, chosen context revision, precision decision and original evidence. Reproduction must not resolve newer definitions implicitly. Export the declared local interfaces: `context_reference.rs`, `conversion_trace.rs`, `factor_reference.rs`, `precision_evidence.rs`, `reproducibility.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `context_reference.rs`, `conversion_trace.rs`, `factor_reference.rs`, `precision_evidence.rs`, `reproducibility.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Src Conversion Evidence module boundary
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid conversion / evidence public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Affine conversion (NotRun). Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. In a synthetic composition fixture, import each previously qualified child (`context_reference.rs`, `conversion_trace.rs`, `factor_reference.rs`, `precision_evidence.rs`, `reproducibility.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
