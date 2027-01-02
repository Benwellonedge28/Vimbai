<!-- Book collection scope view; planned design only, no implementation claimed. -->

# Ownership

This file owns book collection scope view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

New Company cannot automatically inherit a predecessor Book collection.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Book collection scope view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped collection records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating book collection scope view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteCollectionEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: New Company cannot automatically inherit a predecessor Book collection. No external or owner state changes.

## As built, 2027-01-02

Built in `collection.rs`. Tested by `a_new_company_does_not_inherit_a_collection`.
