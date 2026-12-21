<!-- Six-Book scoped discovery; planned design only, no implementation claimed. -->

# Ownership

This file owns six-book scoped discovery for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Discover only explicitly visible profiles and preserve legacy ambiguous state.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Six-Book scoped discovery
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped discovery records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating six-book scoped discovery.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteDiscoveryEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Discover only explicitly visible profiles and preserve legacy ambiguous state. No external or owner state changes.
