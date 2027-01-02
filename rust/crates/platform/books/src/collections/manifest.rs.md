<!-- Collection coverage manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns collection coverage manifest for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Package metadata without all components stays incomplete.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Collection coverage manifest
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped manifest records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating collection coverage manifest.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteManifestEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Package metadata without all components stays incomplete. No external or owner state changes.

## As built, 2027-01-02

Built in `manifest.rs`. Tested by `a_missing_record_leaves_it_incomplete`.
