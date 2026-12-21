<!-- Multimodal workload transfer contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the workload transfer contract for Multimodal `distributed`. The planned target `src/distributed/workload_transfer.rs` appears in the pinned master at source line 2238.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. For workload transfer, bind the distributed record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
authorized original media and declared type
   ↓
Multimodal workload transfer contract
   ↓
bounded derivative staging
~~~

# Scalability

No semantic limit is imposed on eligible workload transfer work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Upload loses a final page after storing two ranges. Resume the missing page only; extraction remains incomplete and there is no silent partial approval. Verify the workload transfer result tracks its own scoped evidence; an unavailable owner result stays unresolved.
