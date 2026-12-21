<!-- Show disputed interpretation separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned dispute status.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

No automatic change of agreement or claim of adjudication.

# Integration

~~~text
Agreement clause and unresolved proposal dispute
   ↓
Show disputed interpretation separately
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

**Proposed; NotRun.** **NotRun.** A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending.
