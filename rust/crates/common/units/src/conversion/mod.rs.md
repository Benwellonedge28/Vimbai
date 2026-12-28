# conversion/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Conversion interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility.rs`, `conversion_factor.rs`, `conversion_policy.rs`, `conversion_request.rs`, `conversion_result.rs`, `conversion_rule.rs`, `engine.rs`. The pinned owner design declares `src/conversion/mod.rs` at line 636.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use a qualified rule with explicit source and target. Linear scaling is exact before any recorded final precision policy; reject noninvertible inverse requests. Export the declared local interfaces: `affine/`, `compatibility.rs`, `contextual/`, `conversion_factor.rs`, `conversion_policy.rs`, `conversion_request.rs`, `conversion_result.rs`, `conversion_rule.rs`, `engine.rs`, `evidence/`, `graph/`, `linear/`, `nonlinear/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `compatibility.rs`, `conversion_factor.rs`, `conversion_policy.rs`, `conversion_request.rs`, `conversion_result.rs`, `conversion_rule.rs`, `engine.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Src Conversion interface composition
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid conversion public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Affine conversion (NotRun). Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. For this module, compare closure over `compatibility.rs`, `conversion_factor.rs`, `conversion_policy.rs`, `conversion_request.rs`, `conversion_result.rs`, `conversion_rule.rs`, `engine.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
