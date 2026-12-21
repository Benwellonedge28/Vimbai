<!-- Authorize exact revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped decision binding.

# Does not own

This file does not own Issuing or posting.

# Invariants

Require current authority and unchanged source digest.

# Integration

~~~text
Qualified proposal
   ↓
Authorize exact revision
   ↓
Issuance owner
~~~

# Scalability

Index decisions.

# Determinism

Pin action revision.

# Resource safety

No stale approval reuse.

# Errors

StaleApproval.

# Serialization

Decision and digest.

# Testing

**Proposed; NotRun.** Approving USD10 allows issuance only; original immutable.
