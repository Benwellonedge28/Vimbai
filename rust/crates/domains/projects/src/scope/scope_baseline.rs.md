<!-- Stable approved boundary shape; planned design only, no implementation claimed. -->

# Ownership

This file owns record exactly which scope revision governance approved.

# Does not own

This file does not own changing authorization for successor.

# Invariants

A stays historical on rebaseline; stale B cannot apply when another pointer wins.

# Integration

~~~text
Scope revision and qualified decision
   ↓
Stable approved boundary shape
   ↓
Historical and current boundary resolver
~~~

# Scalability

Read scope slices under frozen editions.

# Determinism

Bind approval to scope digest and expected active rev.

# Resource safety

No implicit active-state overwrite.

# Errors

StaleScopeBasis.

# Serialization

Keep both historical and current scope refs.

# Testing

**Proposed; NotRun.** Race one winner and preserve A history.
