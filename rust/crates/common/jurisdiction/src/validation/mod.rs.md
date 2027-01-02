## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is the checks of the files it names.

<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `administrative.rs`, `authority.rs`, `context.rs`, `country.rs`, `definition.rs`, `identity.rs`, `legal_system.rs`, `recognition.rs`, `registry.rs`, `relationship.rs`, `scope.rs`, `standards.rs`, `temporal.rs`, `territory.rs`, `treaty.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 989.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Check the named reference or relationship in its declared context. An unresolved competing claim returns an issue, not a collapsed winner. Export the declared local interfaces: `administrative.rs`, `authority.rs`, `context.rs`, `country.rs`, `definition.rs`, `identity.rs`, `legal_system.rs`, `recognition.rs`, `registry.rs`, `relationship.rs`, `scope.rs`, `standards.rs`, `temporal.rs`, `territory.rs`, `treaty.rs`, `validation_report.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `administrative.rs`, `authority.rs`, `context.rs`, `country.rs`, `definition.rs`, `identity.rs`, `legal_system.rs`, `recognition.rs`, `registry.rs`, `relationship.rs`, `scope.rs`, `standards.rs`, `temporal.rs`, `territory.rs`, `treaty.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
activity context and effective reference data
   ↓
Src Validation module boundary
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid validation public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Activity scope (NotRun). An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. In a synthetic composition fixture, import each previously qualified child (`administrative.rs`, `authority.rs`, `context.rs`, `country.rs`, `definition.rs`, `identity.rs`, `legal_system.rs`, `recognition.rs`, `registry.rs`, `relationship.rs`, `scope.rs`, `standards.rs`, `temporal.rs`, `territory.rs`, `treaty.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
