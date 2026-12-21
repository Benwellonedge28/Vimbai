<!-- Bind response to supported reader version; planned design only, no implementation claimed. -->

# Ownership

This file owns Compatibility decision without source rewrite.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Old readers must not gain invoice scope after migration.

# Integration

~~~text
Qualified negotiated version and original profile
   ↓
Bind response to supported reader version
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
