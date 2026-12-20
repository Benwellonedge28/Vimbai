<!-- Preserve additional claim evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed linked debit document.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Do not reuse credit sign convention or imply transfer.

# Integration

~~~text
Admitted note class and original invoice proof
   ↓
Preserve additional claim evidence independently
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

**Proposed; NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement.
