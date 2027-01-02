## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is the rows a Book keeps in `rust/crates/platform/books/src/configuration/places.rs`, with who said it and when.

<!-- Jurisdiction context evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **context evidence** for `jurisdiction/context`. Planned target `src/context/context_evidence.rs` appears in the pinned design at source line 797; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Evaluate only explicitly supplied dimension, date and source context. Preserve the separate positions when multiple eligible candidates remain. Carry context evidence as a typed element of the context boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
activity context and effective reference data
   ↓
Jurisdiction context evidence contract
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid context evidence inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Activity scope (NotRun).** An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. Verify the context evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
