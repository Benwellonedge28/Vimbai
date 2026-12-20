<!-- Adapters/Wire legacy string error mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy string error mapping contract for Wire `errors/mapping`. The planned target `src/errors/mapping/legacy_string_error_mapping.rs` appears in the pinned master at source line 2763.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For legacy string error mapping, bind the errors / mapping record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Adapters/Wire legacy string error mapping contract
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible legacy string error mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record. Verify the legacy string error mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
