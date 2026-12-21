<!-- Pin criteria edition before review; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned criteria view.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Changing eligibility criteria cannot silently rewrite prior enrolments.

# Integration

~~~text
Approved programme policy and effective date
   ↓
Pin criteria edition before review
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
