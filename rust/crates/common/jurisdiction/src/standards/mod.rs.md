## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Codes that others give places.

<!-- Src Standards interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `external_mapping.rs`, `standard_reference.rs`, `standard_version.rs`. The pinned owner design declares `src/standards/mod.rs` at line 837.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Map codes using source authority and edition. Do not overwrite old identifiers or treat approximate cross-references as identical. Export the declared local interfaces: `cross_reference/`, `external_mapping.rs`, `gleif/`, `iso_3166/`, `national/`, `standard_reference.rs`, `standard_version.rs`, `un_locode/`, `un_m49/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `external_mapping.rs`, `standard_reference.rs`, `standard_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Src Standards interface composition
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid standards public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Qualified identities (NotRun). Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. For this module, compare closure over `external_mapping.rs`, `standard_reference.rs`, `standard_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
