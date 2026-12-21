<!-- Adapters/Wire reporting representation verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reporting representation verification contract for Wire `reporting_binding`. The planned target `src/reporting_binding/reporting_representation_verification.rs` appears in the pinned master at source line 2134.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. For reporting representation verification, bind the reporting binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
qualified extraction references, presentation rules and destination policy
   ↓
Adapters/Wire reporting representation verification contract
   ↓
authorized Review and reporting readers
~~~

# Scalability

No semantic limit is imposed on eligible reporting representation verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Export a redacted receipt to an authorized reader, excluding private hidden fields. Correcting the original invalidates any approval bound to the prior extraction edition. Verify the reporting representation verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
