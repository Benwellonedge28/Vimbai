<!-- Bind control evidence to effective directors; planned design only, no implementation claimed. -->

# Ownership

This file owns Reproducible governing control view.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Expired signer cannot certify a new control edition.

# Integration

~~~text
Board revision and internal control snapshot
   ↓
Bind control evidence to effective directors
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

**Proposed; NotRun.** **NotRun.** A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
