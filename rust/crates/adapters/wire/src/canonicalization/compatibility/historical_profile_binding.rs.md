<!-- Canonicalization / historical profile binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical profile binding contract for Wire `canonicalization/compatibility`. The planned target `src/canonicalization/compatibility/historical_profile_binding.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1390.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For historical profile binding, bind the canonicalization / compatibility record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Canonicalization / historical profile binding
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible historical profile binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/canonicalization/compatibility/historical_profile_binding.rs, use an isolated fixture for this contract: For historical profile binding, bind the canonicalization / compatibility record to approved scope, version and original evidence. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
