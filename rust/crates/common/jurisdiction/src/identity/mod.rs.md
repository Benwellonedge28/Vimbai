## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Identities of places, revisions and authorities, the namespaces that hold them, and codes that others give places.

<!-- Src Identity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_id.rs`, `canonical_identity.rs`, `collision.rs`, `country_id.rs`, `definition_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `jurisdiction_id.rs`, `legal_system_id.rs`, `namespace.rs`, `regime_id.rs`, `territory_id.rs`. The pinned owner design declares `src/identity/mod.rs` at line 448.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Define stable identities and editioned relationships; retain original labels, source perspective and effective validity, even when multiple definitions coexist. Export the declared local interfaces: `authority_id.rs`, `canonical_identity.rs`, `collision.rs`, `country_id.rs`, `definition_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `jurisdiction_id.rs`, `legal_system_id.rs`, `namespace.rs`, `regime_id.rs`, `territory_id.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `authority_id.rs`, `canonical_identity.rs`, `collision.rs`, `country_id.rs`, `definition_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `jurisdiction_id.rs`, `legal_system_id.rs`, `namespace.rs`, `regime_id.rs`, `territory_id.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Src Identity interface composition
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid identity public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Qualified identities (NotRun). Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. For this module, compare closure over `authority_id.rs`, `canonical_identity.rs`, `collision.rs`, `country_id.rs`, `definition_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `jurisdiction_id.rs`, `legal_system_id.rs`, `namespace.rs`, `regime_id.rs`, `territory_id.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
