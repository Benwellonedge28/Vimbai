## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `identity/event_id.rs`, `identity/event_namespace.rs`; the rest waits for a user that needs it.

<!-- Scoped identity validation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking whether an opaque event identity is admissible for the requested scope and version.

# Does not own

This file does not own verifying financial effects or assigning access.

# Invariants

Matching bytes and amounts do not authorize a fact from another Book. Reused local operation ID with changed scoped intent remains conflict.

# Integration

~~~text
Qualified event envelope and current scope
   ↓
Scoped identity validation
   ↓
Event validation
~~~

# Scalability

Resolve exact IDs with bounded lookup.

# Determinism

Pin namespace, object revision and declared semantic identity.

# Resource safety

Withhold foreign event existence when denying scope.

# Errors

ForeignScope, UnknownIdentity and DuplicateConflict differ.

# Serialization

Store qualified lookup context and permitted outcome code without private payload.

# Testing

**Proposed; NotRun.** Intact evidence from another Book with same amounts and ID-looking metadata must be refused.
