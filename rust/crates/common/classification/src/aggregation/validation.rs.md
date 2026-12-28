## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `RollupPlan` in `aggregation/rollup_plan.rs`.

<!-- Qualified classification rollup validation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking mutually compatible mapping and coverage before aggregation.

# Does not own

This file does not own assigning weights, recognizing accounting or changing source values.

# Invariants

Unknown allocation or overlapping membership blocks qualified totals. Preserve original components while awaiting explicit policy.

# Integration

~~~text
Qualified scoped components and crosswalk allocation evidence
   ↓
Qualified classification rollup validation
   ↓
Classification reporting
~~~

# Scalability

Stream sorted qualified inputs; bound duplicate detection work.

# Determinism

Pin coverage expectations, mapping edition and exact units.

# Resource safety

Do not copy measures across unresolved paths.

# Errors

Overlap, WeightsIncomplete and UnqualifiedBasis differ.

# Serialization

Record components, qualified relation refs and completeness state.

# Testing

**Proposed; NotRun.** One source with two unweighted targets remains source-only, not a duplicated total.
