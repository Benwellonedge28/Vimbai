<!-- Bind historical buckets to original creditor identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Covered exact creditor view.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Equal totals with swapped creditor IDs block.

# Integration

~~~text
Scoped creditor, original open items and due date evidence
   ↓
Bind historical buckets to original creditor identity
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked.
