<!-- Privacy binding / pseudonym reference binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the pseudonym reference binding contract for Wire `privacy_binding`. The planned target `src/privacy_binding/pseudonym_reference_binding.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 1829.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. For pseudonym reference binding, bind the privacy binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
qualified extraction references, presentation rules and destination policy
   ↓
Privacy binding / pseudonym reference binding
   ↓
authorized Review and reporting readers
~~~

# Scalability

No semantic limit is imposed on eligible pseudonym reference binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/privacy_binding/pseudonym_reference_binding.rs, use an isolated fixture for this contract: For pseudonym reference binding, bind the privacy binding record to approved scope, version and original evidence. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
