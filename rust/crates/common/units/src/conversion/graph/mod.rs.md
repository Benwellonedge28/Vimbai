# conversion/graph/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Every unit has one size in the basic units of its dimensions, so there is one way between any two and no graph to check; see `conversion/engine.rs`.

<!-- Src Conversion Graph interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ambiguity.rs`, `consistency.rs`, `conversion_graph.rs`, `cycle_validation.rs`, `edge.rs`, `path.rs`, `path_resolution.rs`. The pinned owner design declares `src/conversion/graph/mod.rs` at line 673.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualify each edge with applicability and compatible kinds; reject inconsistent candidate paths instead of relying on insertion order. Export the declared local interfaces: `ambiguity.rs`, `consistency.rs`, `conversion_graph.rs`, `cycle_validation.rs`, `edge.rs`, `path.rs`, `path_resolution.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `ambiguity.rs`, `consistency.rs`, `conversion_graph.rs`, `cycle_validation.rs`, `edge.rs`, `path.rs`, `path_resolution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Src Conversion Graph interface composition
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid conversion / graph public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Affine conversion (NotRun). Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. For this module, compare closure over `ambiguity.rs`, `consistency.rs`, `conversion_graph.rs`, `cycle_validation.rs`, `edge.rs`, `path.rs`, `path_resolution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
