<!-- Identify maintainable object; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable scoped ID and referential checks.

# Does not own

This file does not own Asset register or legal ownership.

# Invariants

Equipment nickname is not identity

# Integration

~~~text
Assets or equipment refs and scope evidence
   ↓
Identify maintainable object
   ↓
Maintenance aggregate lookup
~~~

# Scalability

Index composite key

# Determinism

Immutable identity through rename

# Resource safety

No raw foreign lookup errors

# Errors

Identifier conflict distinct from wrong scope

# Serialization

Scoped object ID and source ref

# Testing

**Proposed; NotRun.** Two Books with same label stay independent
