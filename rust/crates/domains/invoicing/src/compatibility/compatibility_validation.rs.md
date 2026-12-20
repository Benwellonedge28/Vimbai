<!-- Prevent identity-preserving cutover from using equal totals; planned design only, no implementation claimed. -->

# Ownership

This file owns Accepted or blocked compatibility.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Different customer IDs cannot be replaced by matching target amounts.

# Integration

~~~text
Legacy and proposed scoped invoice maps
   ↓
Prevent identity-preserving cutover from using equal totals
   ↓
Authorized document and accounting evidence views
~~~

# Scalability

Page scoped history and receipts pinned to exact requested cut.

# Determinism

Retain original ID, currency, effective status and source version.

# Resource safety

No stale data or missing proof can qualify protected effect.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Version exact underlying scoped references and evidence classes.

# Testing

**Proposed; NotRun.** Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results.
