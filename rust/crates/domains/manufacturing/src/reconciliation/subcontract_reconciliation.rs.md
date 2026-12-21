<!-- Outstanding contractor chain state; planned design only, no implementation claimed. -->

# Ownership

This file owns outstanding contractor chain state.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not assume accepted output from supplied invoice.

# Integration

~~~text
Qualified manufacturing evidence for subcontract reconciliation
   ↓
Outstanding contractor chain state
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped subcontract reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing subcontract reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing subcontract reconciliation evidence.

# Errors

MissingSubcontractReconciliationEvidence, ScopeMismatch.

# Serialization

Encode outstanding contractor chain state with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Sent eight, confirmed six, outputs verified four, accepted three.
