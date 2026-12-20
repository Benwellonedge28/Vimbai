<!-- Units context reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **context reference** for `units/conversion/evidence`. Planned target `src/conversion/evidence/context_reference.rs` appears in the pinned design at source line 685; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Capture each rule edge, chosen context revision, precision decision and original evidence. Reproduction must not resolve newer definitions implicitly. Validate context reference in its namespace and edition; compare qualified references rather than bare labels.

# Integration

~~~text
qualified conversion and rule catalogue
   ↓
Units context reference contract
   ↓
typed quantity consumers
~~~

# Scalability

No semantic limit is imposed on valid context reference inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified rule edition and canonical edge sequences. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound graph traversal, expression depth and intermediate arithmetic. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidDomain`, `InconsistentPath`, `NonInvertible`, `ContextMissing`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `fromUnit`, `toUnit`, `ruleId`, `ruleEdition`, `kind`, `contextRef`, `precisionRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Affine conversion (NotRun).** Using factor 9/5 and offset 32, 10 °C absolute becomes 50 °F; an interval of 10 °C becomes 18 °F. Conflicting eligible factors block selection, and replay uses the recorded edition. Verify the context reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
