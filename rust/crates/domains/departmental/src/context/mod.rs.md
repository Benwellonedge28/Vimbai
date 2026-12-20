<!-- Src Context interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actor.rs`, `authority_evidence.rs`, `book.rs`, `department.rs`, `departmental_context.rs`, `effective_context.rs`, `jurisdiction.rs`, `legal_entity_reference.rs`, `operating_entity_reference.rs`, `organisation.rs`, `reporting_context.rs`, `validation.rs`. The pinned owner design declares `src/context/mod.rs` at line 513.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `actor.rs`, `authority_evidence.rs`, `book.rs`, `department.rs`, `departmental_context.rs`, `effective_context.rs`, `jurisdiction.rs`, `legal_entity_reference.rs`, `operating_entity_reference.rs`, `organisation.rs`, `reporting_context.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `actor.rs`, `authority_evidence.rs`, `book.rs`, `department.rs`, `departmental_context.rs`, `effective_context.rs`, `jurisdiction.rs`, `legal_entity_reference.rs`, `operating_entity_reference.rs`, `organisation.rs`, `reporting_context.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified role, Book and organizational authorities
   ↓
Src Context interface composition
   ↓
department command and read guards
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope and qualified context edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for Book, entity, purpose, effective version and authority scope. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Preserve department ID and recheck scope. Rename a department with active historical reports. Resolve original old-name alias at recorded interval while keeping one canonical ID. A second department with same code in another legal entity remains separate; among six Book contexts profile alone cannot read, mutate or grant membership. For this module, compare closure over `actor.rs`, `authority_evidence.rs`, `book.rs`, `department.rs`, `departmental_context.rs`, `effective_context.rs`, `jurisdiction.rs`, `legal_entity_reference.rs`, `operating_entity_reference.rs`, `organisation.rs`, `reporting_context.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
