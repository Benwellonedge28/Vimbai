<!-- Bind maintenance scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve work context from exact Book and object identity.

# Does not own

This file does not own Tenancy, operator authority or Ledger.

# Invariants

No label-only binding and stale context cannot mutate

# Integration

~~~text
Books scope and owner evidence
   ↓
Bind maintenance scope
   ↓
Maintenance admission
~~~

# Scalability

Index full scoped key

# Determinism

Pin exact object rev and scope evidence

# Resource safety

Deny cross-Book read before object load

# Errors

Stale distinct internally from forbidden

# Serialization

Book, object ID and revision

# Testing

**Proposed; NotRun.** Identical label in two Books never cross-binds
