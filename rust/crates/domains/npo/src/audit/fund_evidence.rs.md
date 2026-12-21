<!-- Preserve eligible restricted balance evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Reasoned availability view by programme.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Keep USD30 eligible to correct programme only; no movement.

# Integration

~~~text
Restricted source and covered commitments
   ↓
Preserve eligible restricted balance evidence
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

**Proposed; NotRun.** **NotRun.** USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
