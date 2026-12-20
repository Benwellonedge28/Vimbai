<!-- Registry health split by edition; planned design only, no implementation claimed. -->

# Ownership

This file owns registry health split by edition for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Current installed edition may remain qualified when successor incomplete.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Registry health split by edition
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped registry health records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating registry health split by edition.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRegistryHealthEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Current installed edition may remain qualified when successor incomplete. No external or owner state changes.
