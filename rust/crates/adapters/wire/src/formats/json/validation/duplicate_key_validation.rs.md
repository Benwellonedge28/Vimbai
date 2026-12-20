<!-- Adapters/Wire duplicate key validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the duplicate key validation contract for Wire `formats/json/validation`. The planned target `src/formats/json/validation/duplicate_key_validation.rs` appears in the pinned master at source line 1264.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For duplicate key validation, bind the formats / json / validation record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Adapters/Wire duplicate key validation contract
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible duplicate key validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record. Verify the duplicate key validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
