<!-- Record referral proposal without sending it; planned design only, no implementation claimed. -->

# Ownership

This file owns Staged referral evidence.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Proposal or export permission does not imply actual communication.

# Integration

~~~text
Current authorization and approved intended recipient class
   ↓
Record referral proposal without sending it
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
