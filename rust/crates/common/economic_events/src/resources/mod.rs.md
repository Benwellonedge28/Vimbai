## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What moved, other than money.

<!-- Src Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resources module interfaces, including `resource_batch_reference.rs`, `resource_condition.rs`, `resource_location_reference.rs`, `resource_quantity.rs`, `resource_reference.rs`, `resource_relationship.rs`, `resource_role.rs`, `resource_serial_reference.rs`, `resource_type.rs`, `resource_validation.rs`. The pinned owner design declares `src/resources/mod.rs` at line 456.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `resource_batch_reference`, `resource_condition`, `resource_location_reference`, `resource_quantity`, `resource_reference`, `resource_relationship`, `resource_role`, `resource_serial_reference`, `resource_type`, `resource_validation`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `resource_batch_reference.rs`, `resource_condition.rs`, `resource_location_reference.rs`, `resource_quantity.rs`, `resource_reference.rs`, `resource_relationship.rs`, `resource_role.rs`, `resource_serial_reference.rs`, `resource_type.rs`, `resource_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized asset, stock and service owners
   ↓
Src Resources module boundary
   ↓
Economic resource references
~~~

# Scalability

No semantic limit is imposed on valid resources records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `resource_ref`, `role`, `unit`, `quantity`, `owner_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Scope, stable identity and exact temporal facts (NotRun). Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. In a synthetic composition fixture, import each previously qualified child (`resource_batch_reference.rs`, `resource_condition.rs`, `resource_location_reference.rs`, `resource_quantity.rs`, `resource_reference.rs`, `resource_relationship.rs`, `resource_role.rs`, `resource_serial_reference.rs`, `resource_type.rs`, `resource_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
