<!-- Verification owner receipt reader; planned design only, no implementation claimed. -->

# Ownership

This file owns verification owner receipt reader for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Provider metadata alone cannot establish recoverable data.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Verification owner receipt reader
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped verification provider records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating verification owner receipt reader.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteVerificationProviderEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Provider metadata alone cannot establish recoverable data. No external or owner state changes.

## As built, 2027-01-02

Built in `verification_provider.rs`. Tested by `metadata_alone_does_not_show_recovery`.
