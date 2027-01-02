<!-- Book registry version history; planned design only, no implementation claimed. -->

# Ownership

This file owns book registry version history for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Approved profile transition keeps prior descriptor editions reproducible.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Book registry version history
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped versioning records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating book registry version history.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteVersioningEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Approved profile transition keeps prior descriptor editions reproducible. No external or owner state changes.

## As built, 2027-01-02

Built in `versioning.rs`. Tested by `a_new_edition_leaves_a_book_on_the_old_one_reproducible`.
