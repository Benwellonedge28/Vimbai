<!-- Local descriptor discovery view; planned design only, no implementation claimed. -->

# Ownership

This file owns local descriptor discovery view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Local metadata without active provider cannot show executable.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Local descriptor discovery view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped local records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating local descriptor discovery view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteLocalEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Local metadata without active provider cannot show executable. No external or owner state changes.
