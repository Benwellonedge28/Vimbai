<!-- Historical collection descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns historical collection descriptor for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Read old profile labels at their cut without transferring underlying records.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Historical collection descriptor
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped descriptor records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating historical collection descriptor.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteDescriptorEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Read old profile labels at their cut without transferring underlying records. No external or owner state changes.

## As built, 2027-01-02

Built in `descriptor.rs`. Tested by `an_old_label_is_read_as_it_was`.
