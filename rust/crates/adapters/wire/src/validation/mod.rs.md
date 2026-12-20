<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `validation_context.rs`, `validation_issue.rs`, `validation_path.rs`, `validation_request.rs`, `validation_result.rs`. The pinned owner design declares `src/validation/mod.rs` at line 1495.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. Expose only the mapped local interfaces: `constraints/`, `outcomes/`, `structural/`, `types/`, `validation_context.rs`, `validation_issue.rs`, `validation_path.rs`, `validation_request.rs`, `validation_result.rs`. Importing starts neither processing nor financial effects. Expose each previously verified child interface only in its declared role: `validation_context.rs`, `validation_issue.rs`, `validation_path.rs`, `validation_request.rs`, `validation_result.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped input bytes and approved codec policy
   ↓
Src Validation module boundary
   ↓
bounded decoding and compatible handoff
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record. In a synthetic composition fixture, import each previously qualified child (`validation_context.rs`, `validation_issue.rs`, `validation_path.rs`, `validation_request.rs`, `validation_result.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
