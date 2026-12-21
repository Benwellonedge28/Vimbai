<!-- Src Compression interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compressed_stream_binding.rs`, `compression_binding.rs`, `compression_descriptor.rs`, `compression_profile.rs`, `compression_registry.rs`, `compression_verification.rs`, `decompression_binding.rs`, `decompression_budget.rs`, `expansion_ratio_validation.rs`. The pinned owner design declares `src/compression/mod.rs` at line 1730.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. Expose only the mapped local interfaces: `compressed_stream_binding.rs`, `compression_binding.rs`, `compression_descriptor.rs`, `compression_profile.rs`, `compression_registry.rs`, `compression_verification.rs`, `decompression_binding.rs`, `decompression_budget.rs`, `expansion_ratio_validation.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `compressed_stream_binding.rs`, `compression_binding.rs`, `compression_descriptor.rs`, `compression_profile.rs`, `compression_registry.rs`, `compression_verification.rs`, `decompression_binding.rs`, `decompression_budget.rs`, `expansion_ratio_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Src Compression interface composition
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible compression module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record. For this module, compare closure over `compressed_stream_binding.rs`, `compression_binding.rs`, `compression_descriptor.rs`, `compression_profile.rs`, `compression_registry.rs`, `compression_verification.rs`, `decompression_binding.rs`, `decompression_budget.rs`, `expansion_ratio_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
