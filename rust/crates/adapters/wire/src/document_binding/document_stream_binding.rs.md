<!-- Adapters/Wire document stream binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the document stream binding contract for Wire `document_binding`. The planned target `src/document_binding/document_stream_binding.rs` appears in the pinned master at source line 1942.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. For document stream binding, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

# Integration

~~~text
qualified extraction references, presentation rules and destination policy
   ↓
Adapters/Wire document stream binding contract
   ↓
authorized Review and reporting readers
~~~

# Scalability

No semantic limit is imposed on eligible document stream binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Export a redacted receipt to an authorized reader, excluding private hidden fields. Correcting the original invalidates any approval bound to the prior extraction edition. Verify the document stream binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
