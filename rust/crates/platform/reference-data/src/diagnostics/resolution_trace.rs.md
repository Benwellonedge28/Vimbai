<!-- Typed lookup reason tracing; planned design only, no implementation claimed. -->

# Ownership

This file owns typed lookup reason tracing for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Unrecognized currency results in unsupported explanation, not guessed precision.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Typed lookup reason tracing
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped resolution trace records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating typed lookup reason tracing.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteResolutionTraceEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Unrecognized currency results in unsupported explanation, not guessed precision. No external or owner state changes.
