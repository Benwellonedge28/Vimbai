<!-- Track scope-correct relationship observations; planned design only, no implementation claimed. -->

# Ownership

This file owns Read-only current and stale flags.

# Does not own

This file does not own Approval of funding, external funds execution, posting or credentials.

# Invariants

Same lender display never extends scope.

# Integration

~~~text
Qualified institution relationship evidence and Book
   ↓
Track scope-correct relationship observations
   ↓
Authorized administrative and advisory evidence consumers
~~~

# Scalability

Page bounded original sources under one fixed effective cut.

# Determinism

Pin original scope, Money denomination, authorized rules and exact evidence editions.

# Resource safety

Do not mutate financial or application authority from partial evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry original scoped links with exact values and separately qualified stages.

# Testing

**Proposed; NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt.
