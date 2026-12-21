<!-- Classify maturity separately from due-date estimate; planned design only, no implementation claimed. -->

# Ownership

This file owns Coverage-labelled maturity bands.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

Keep unsupported dates explicit.

# Integration

~~~text
Qualified schedule and same-cut outstanding balances
   ↓
Classify maturity separately from due-date estimate
   ↓
Authorized administrative and historical evidence consumers
~~~

# Scalability

Page scoped facts and receipts under a fixed complete cut.

# Determinism

Pin original stable ID, exact native roles and effective revision.

# Resource safety

No mutation or disclosure from missing or stale proof.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact scoped original evidence with separate qualification status.

# Testing

**Proposed; NotRun.** Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot.
