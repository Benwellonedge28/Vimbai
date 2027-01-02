## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Exact event lifecycle transition qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking permitted state advancement for the qualified event/schema edition.

# Does not own

This file does not own activating registry or forcing incomplete evidence to pass.

# Invariants

Matching number of definitions cannot certify required missing meaning. Legacy compatible data remains under original schema.

# Integration

~~~text
Registry metadata, operation and original decoded event
   ↓
Exact event lifecycle transition qualification
   ↓
Economic lifecycle gate
~~~

# Scalability

Resolve intended state and schema version only.

# Determinism

Freeze transition policy and source revision.

# Resource safety

Do not change active state on typed refusal.

# Errors

SchemaMeaningUnavailable, TransitionDenied and StateConflict differ.

# Serialization

Store previous state, requested transition, schema and checked receipt.

# Testing

**Proposed; NotRun.** Unknown mandatory source mapping blocks transition without changing active interpretation.
