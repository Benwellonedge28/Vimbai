<!-- Src Operations Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `domain_contract_binding.rs`, `resource_type_binding.rs`. The pinned owner design declares `src/operations/classification/mod.rs` at line 816.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate local save, transport acceptance, durable sync storage, owner application and posting. Resolve unknown effects by original scoped ID; same identity with changed payload is conflict, not retry. Expose only these mapped local interfaces: `classification_validation.rs`, `domain_contract_binding.rs`, `operation_type_binding.rs`, `resource_type_binding.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `domain_contract_binding.rs`, `resource_type_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
source operation and versioned change references
   ↓
Src Operations Classification module boundary
   ↓
authorized delivery and qualified effect lookup
~~~

# Scalability

No semantic limit is imposed on eligible operations / classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PayloadConflict`, `OutcomeUnknown`, `SequenceGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `change_digest_ref`, `stream_sequence`, `causal_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose the reply after durable owner application. Lookup yields the same original result; a second submission is not applied and the replica does not infer posting from transport ACK. In a synthetic composition fixture, import each previously qualified child (`domain_contract_binding.rs`, `resource_type_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
