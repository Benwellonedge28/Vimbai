<!-- Src Quality Control Control Charts interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `count_chart.rs`, `ewma.rs`, `proportion_chart.rs`, `range_chart.rs`, `standard_deviation_chart.rs`, `x_bar.rs`. The pinned owner design declares `src/quality_control/control_charts/mod.rs` at line 1272.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`count_chart`, `cusum`, `ewma`, `proportion_chart`, `range_chart`, `standard_deviation_chart`, `x_bar`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `count_chart.rs`, `ewma.rs`, `proportion_chart.rs`, `range_chart.rs`, `standard_deviation_chart.rs`, `x_bar.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Scoped authorized administrative measurements
   ↓
Src Quality Control Control Charts interface composition
   ↓
Statistical monitoring graphs
~~~

# Scalability

No semantic limit is imposed on legitimate quality control/control charts data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `chart_ref`, `observation_ref`, `limits`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Streaming, duplicate partitions and approximate accuracy (NotRun). Partition same scoped eligible [1,3,5] into P1 [1,3] and P2 [5]. Recombine once to reproduce mean 3 and declared variance; replay original P1 must not change the result. A conflicting partition reuse or watermark gap remains unresolved and cannot look complete. Sketch approximations include selected accuracy and compatibility bounds. For this module, compare closure over `count_chart.rs`, `ewma.rs`, `proportion_chart.rs`, `range_chart.rs`, `standard_deviation_chart.rs`, `x_bar.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
