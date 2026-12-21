<!-- Track draft date validity independent of issue; planned design only, no implementation claimed. -->

# Ownership

This file owns Current/expired provisional status.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Valid pro forma cannot confer issue authorization.

# Integration

~~~text
Scoped prepared time and accepted expiry policy
   ↓
Track draft date validity independent of issue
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

**Proposed; NotRun.** A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number.
