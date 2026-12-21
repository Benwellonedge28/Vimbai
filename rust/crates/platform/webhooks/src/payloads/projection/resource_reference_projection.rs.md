<!-- Allowlisted resource projection; planned design only, no implementation claimed. -->

# Ownership

This file owns selecting approved webhook resource reference fields.

# Does not own

This file does not own mutating events or sending internal metadata.

# Invariants

Source event stays immutable; outgoing representation contains only versioned approved reference fields.

# Integration

~~~text
Scoped event and allowed schema
   ↓
Allowlisted resource projection
   ↓
Payload serializer
~~~

# Scalability

Bound resource list handling per event.

# Determinism

Pin projection and schema editions.

# Resource safety

Remove non-allowlisted values before serialization and logging.

# Errors

UnknownProjection and ScopeMismatch yield no payload.

# Serialization

Separate internal source ref from outbound projected reference.

# Testing

**Proposed; NotRun.** Fixture extra metadata is omitted while allowed reference remains.
