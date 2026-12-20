<!-- Src Errors Categories interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_field.rs`, `incompatible_representation.rs`, `invalid_decimal.rs`, `invalid_identifier.rs`, `invalid_timestamp.rs`, `invalid_type.rs`, `malformed_input.rs`, `missing_field.rs`, `precision_loss.rs`, `resource_exhausted.rs`, `truncated_stream.rs`, `unsupported_format.rs`, `unsupported_schema.rs`, `unsupported_version.rs`. The pinned owner design declares `src/errors/categories/mod.rs` at line 2741.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. Expose only the mapped local interfaces: `duplicate_field.rs`, `incompatible_representation.rs`, `invalid_decimal.rs`, `invalid_identifier.rs`, `invalid_timestamp.rs`, `invalid_type.rs`, `malformed_input.rs`, `missing_field.rs`, `precision_loss.rs`, `resource_exhausted.rs`, `truncated_stream.rs`, `unsupported_format.rs`, `unsupported_schema.rs`, `unsupported_version.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `duplicate_field.rs`, `incompatible_representation.rs`, `invalid_decimal.rs`, `invalid_identifier.rs`, `invalid_timestamp.rs`, `invalid_type.rs`, `malformed_input.rs`, `missing_field.rs`, `precision_loss.rs`, `resource_exhausted.rs`, `truncated_stream.rs`, `unsupported_format.rs`, `unsupported_schema.rs`, `unsupported_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Src Errors Categories interface composition
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible errors / categories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record. For this module, compare closure over `duplicate_field.rs`, `incompatible_representation.rs`, `invalid_decimal.rs`, `invalid_identifier.rs`, `invalid_timestamp.rs`, `invalid_type.rs`, `malformed_input.rs`, `missing_field.rs`, `precision_loss.rs`, `resource_exhausted.rs`, `truncated_stream.rs`, `unsupported_format.rs`, `unsupported_schema.rs`, `unsupported_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
