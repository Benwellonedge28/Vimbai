<!-- Identity qualification state; planned design only, no implementation claimed. -->

# Ownership

This file owns identity qualification state for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Matching totals with inconsistent owner map stays invalid.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Identity qualification state
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped validation records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating identity qualification state.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteValidationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Matching totals with inconsistent owner map stays invalid. No external or owner state changes.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `matching_totals_with_a_bad_owner_map_are_invalid`.
