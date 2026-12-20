<!-- Record qualified selection state; planned design only, no implementation claimed. -->

# Ownership

This file owns Selected or refused candidate projection.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

No inferred enrolment or delivery from selection.

# Integration

~~~text
Criteria revision and scoped decision authority
   ↓
Record qualified selection state
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** A plan targets 100 people, 70 registered and 50 verified deliveries. Report three separate counts; a later revocation blocks identity export without erasing authorized aggregate history.
