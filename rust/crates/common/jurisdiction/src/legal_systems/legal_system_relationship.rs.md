## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: nothing in Vimbai asks which legal system applies yet, and the design leaves the legal reasoning to the parts that own a rule. Accounting standards (P16 step 7) and contracts (step 8) may be its first users.

<!-- Jurisdiction legal system relationship contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **legal system relationship** for `jurisdiction/legal_systems`. Planned target `src/legal_systems/legal_system_relationship.rs` appears in the pinned design at source line 610; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep the named reference and activity-specific scope distinct from administrative ownership; membership or classification is not a legal determination. Carry legal system relationship as a typed element of the legal systems boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
activity context and effective reference data
   ↓
Jurisdiction legal system relationship contract
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid legal system relationship inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Activity scope (NotRun).** An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. Verify the legal system relationship result tracks its own scoped evidence; an unavailable owner result stays unresolved.
