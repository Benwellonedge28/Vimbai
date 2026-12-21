<!-- Preserve minimal projection without invented issuance; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized simplified view with qualified status.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Draft remains unissued regardless of format.

# Integration

~~~text
Scoped invoice data and authoritative issue state
   ↓
Preserve minimal projection without invented issuance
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
