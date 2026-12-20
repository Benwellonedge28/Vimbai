<!-- Prove reconciled invoice effects independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned verified/unresolved outcome.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Do not promote transaction acceptance to ledger posting.

# Integration

~~~text
Original invoice and scoped owner receipted outcome
   ↓
Prove reconciled invoice effects independently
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

**Proposed; NotRun.** Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted.
