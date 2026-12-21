<!-- Src Formats Json module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named json module interfaces, including `json_decoder.rs`, `json_encoder.rs`, `json_profile.rs`, `json_reader.rs`, `json_string_binding.rs`, `json_value_binding.rs`, `json_writer.rs`. The pinned owner design declares `src/formats/json/mod.rs` at line 1253.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. Expose only the mapped local interfaces: `canonical/`, `compatibility/`, `json_decoder.rs`, `json_encoder.rs`, `json_profile.rs`, `json_reader.rs`, `json_string_binding.rs`, `json_value_binding.rs`, `json_writer.rs`, `validation/`. Importing starts neither processing nor financial effects. Expose each previously verified child interface only in its declared role: `json_decoder.rs`, `json_encoder.rs`, `json_profile.rs`, `json_reader.rs`, `json_string_binding.rs`, `json_value_binding.rs`, `json_writer.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Src Formats Json module boundary
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible formats / json module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record. In a synthetic composition fixture, import each previously qualified child (`json_decoder.rs`, `json_encoder.rs`, `json_profile.rs`, `json_reader.rs`, `json_string_binding.rs`, `json_value_binding.rs`, `json_writer.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
