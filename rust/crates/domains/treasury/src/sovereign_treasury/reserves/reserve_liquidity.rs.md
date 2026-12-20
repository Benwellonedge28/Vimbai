<!-- Separate available and restricted reserve observations; planned design only, no implementation claimed. -->

# Ownership

This file owns Native liquidity breakdown.

# Does not own

This file does not own Approval of funding, external funds execution, posting or credentials.

# Invariants

Cannot release restricted balances or count expected assets as available.

# Integration

~~~text
Qualified native reserve classifications
   ↓
Separate available and restricted reserve observations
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available.
