## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification_mapping.rs`, `classification_reference.rs`, `classification_validation.rs`, `classification_version.rs`, `economic_nature.rs`, `event_category.rs`, `event_subcategory.rs`. The pinned owner design declares `src/classification/mod.rs` at line 432.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `classification_mapping`, `classification_reference`, `classification_validation`, `classification_version`, `economic_nature`, `event_category`, `event_subcategory`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `classification_mapping.rs`, `classification_reference.rs`, `classification_validation.rs`, `classification_version.rs`, `economic_nature.rs`, `event_category.rs`, `event_subcategory.rs`. Importing the group dispatches no work.

# Integration

~~~text
Approved taxonomy and qualified fact
   ↓
Src Classification module boundary
   ↓
Economic Event classification
~~~

# Scalability

No semantic limit is imposed on valid classification records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `scheme_ref`, `edition`, `event_ref`, `classification`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Scope, stable identity and exact temporal facts (NotRun). Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. In a synthetic composition fixture, import each previously qualified child (`classification_mapping.rs`, `classification_reference.rs`, `classification_validation.rs`, `classification_version.rs`, `economic_nature.rs`, `event_category.rs`, `event_subcategory.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
