<!-- Historical profile support display; planned design only, no implementation claimed. -->

# Ownership

This file owns historical profile support display for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Retired legacy label remains readable rather than rewritten as Company.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Historical profile support display
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped deprecation records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating historical profile support display.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteDeprecationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Retired legacy label remains readable rather than rewritten as Company. No external or owner state changes.

## As built, 2027-01-02

Built in `deprecation.rs`. Tested by `a_retired_tier_is_read_as_itself`.
