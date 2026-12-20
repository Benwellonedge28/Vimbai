<!-- Authority-qualified edition resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving exact publication edition under a declared publisher scope.

# Does not own

This file does not own legal advice or approving use.

# Invariants

Title-only query can remain ambiguous; never select a registry edition by provider arrival order.

# Integration

~~~text
Approved authority and publication evidence
   ↓
Authority-qualified edition resolution
   ↓
Citation lookup
~~~

# Scalability

Page candidate refs by publisher scope.

# Determinism

Freeze registry revision and exact requested edition.

# Resource safety

Respect authorized catalogue coverage.

# Errors

Ambiguous, NotFound and RegistryUnavailable differ.

# Serialization

Carry query scope and qualified edition refs.

# Testing

**Proposed; NotRun.** Same title across unrelated publishers yields ambiguity until publisher selected.
