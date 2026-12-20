<!-- Keep explicit approved tax result separate; planned design only, no implementation claimed. -->

# Ownership

This file owns Tax calculation reference or unavailable.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

USD95 pre-tax does not establish eligible rate or accepted submission.

# Integration

~~~text
Original issue and qualified Taxation components
   ↓
Keep explicit approved tax result separate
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

**Proposed; NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice.
