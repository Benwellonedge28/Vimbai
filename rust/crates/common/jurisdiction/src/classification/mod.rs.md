## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: the sort of a place is `JurisdictionKind`, and no other classification of places is needed yet.

<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification.rs`, `classification_graph.rs`, `classification_node.rs`, `classification_system.rs`, `mapping.rs`, `validation.rs`. The pinned owner design declares `src/classification/mod.rs` at line 476.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Define stable identities and editioned relationships; retain original labels, source perspective and effective validity, even when multiple definitions coexist. Export the declared local interfaces: `classification.rs`, `classification_graph.rs`, `classification_node.rs`, `classification_system.rs`, `mapping.rs`, `membership.rs`, `validation.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `classification.rs`, `classification_graph.rs`, `classification_node.rs`, `classification_system.rs`, `mapping.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Src Classification module boundary
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid classification public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Qualified identities (NotRun). Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. In a synthetic composition fixture, import each previously qualified child (`classification.rs`, `classification_graph.rs`, `classification_node.rs`, `classification_system.rs`, `mapping.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
