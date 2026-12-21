<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification_policy.rs`, `delivery_class.rs`, `durability_class.rs`, `event_class.rs`, `priority_class.rs`, `retention_class.rs`, `sensitivity_binding.rs`, `visibility_class.rs`. The pinned owner design declares `src/classification/mod.rs` at line 657.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Expose only declared child interfaces: `classification_policy.rs`, `delivery_class.rs`, `durability_class.rs`, `event_class.rs`, `priority_class.rs`, `retention_class.rs`, `sensitivity_binding.rs`, `visibility_class.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `classification_policy.rs`, `delivery_class.rs`, `durability_class.rs`, `event_class.rs`, `priority_class.rs`, `retention_class.rs`, `sensitivity_binding.rs`, `visibility_class.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved producer and registered schema edition
   ↓
Src Classification module boundary
   ↓
qualified event intake
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same event is submitted twice with identical scoped identity/payload; one durable record. Replacing the payload under the same ID returns conflict; scope disagreement blocks admission without a broadcast. In a synthetic composition fixture, import each previously qualified child (`classification_policy.rs`, `delivery_class.rs`, `durability_class.rs`, `event_class.rs`, `priority_class.rs`, `retention_class.rs`, `sensitivity_binding.rs`, `visibility_class.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
