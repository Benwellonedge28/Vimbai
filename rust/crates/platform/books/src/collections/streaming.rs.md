<!-- Chunked collection read evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns chunked collection read evidence for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Missing final chunk stays incomplete despite correct metadata.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Chunked collection read evidence
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped streaming records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating chunked collection read evidence.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteStreamingEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing final chunk stays incomplete despite correct metadata. No external or owner state changes.

## As built, 2027-01-02

Built in `streaming.rs`. Tested by `a_missing_last_chunk_is_incomplete`.
