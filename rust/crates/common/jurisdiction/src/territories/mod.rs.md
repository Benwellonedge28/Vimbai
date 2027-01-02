## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `JurisdictionDefinition` of the kind `CountryOrTerritory`.

<!-- Src Territories interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `administered_territory.rs`, `autonomous_territory.rs`, `dependent_territory.rs`, `overlapping_claim.rs`, `overseas_territory.rs`, `territorial_claim.rs`, `territorial_relationship.rs`, `territorial_scope.rs`, `territorial_status.rs`, `territory.rs`, `territory_definition.rs`. The pinned owner design declares `src/territories/mod.rs` at line 511.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Export the declared local interfaces: `administered_territory.rs`, `autonomous_territory.rs`, `dependent_territory.rs`, `overlapping_claim.rs`, `overseas_territory.rs`, `territorial_claim.rs`, `territorial_relationship.rs`, `territorial_scope.rs`, `territorial_status.rs`, `territory.rs`, `territory_definition.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `administered_territory.rs`, `autonomous_territory.rs`, `dependent_territory.rs`, `overlapping_claim.rs`, `overseas_territory.rs`, `territorial_claim.rs`, `territorial_relationship.rs`, `territorial_scope.rs`, `territorial_status.rs`, `territory.rs`, `territory_definition.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Src Territories interface composition
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid territories public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Qualified identities (NotRun). Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. For this module, compare closure over `administered_territory.rs`, `autonomous_territory.rs`, `dependent_territory.rs`, `overlapping_claim.rs`, `overseas_territory.rs`, `territorial_claim.rs`, `territorial_relationship.rs`, `territorial_scope.rs`, `territorial_status.rs`, `territory.rs`, `territory_definition.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
