<!-- Accepted service unit binding; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped reference to independently accepted service units.

# Does not own

This file does not own delivery acceptance or billing authority.

# Invariants

Only qualified accepted quantity consumes eligible units; unresolved quantity remains visible

# Integration

~~~text
Delivery authority and pricing basis
   ↓
Accepted service unit binding
   ↓
Cost capture and advisory consumers
~~~

# Scalability

page signed acceptance rows by service ID

# Determinism

pin accepted cut and unit price revision

# Resource safety

reject partial evidence masquerading as complete

# Errors

UnqualifiedAcceptance, UnitMismatch

# Serialization

accepted, unresolved and dispatched quantities distinct

# Testing

**Proposed; NotRun.** Ten units dispatched, seven accepted at USD2 give USD14 eligible and three unresolved.
