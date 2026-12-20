<!-- Restrict reserved decision evidence to exact proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns restrict reserved decision evidence to exact proposal for DecisionRef, governed action and consent scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Consent to pricing or valuation does not approve transfer

# Integration

~~~text
Scoped DecisionRef, governed action and consent scope
   ↓
Restrict reserved decision evidence to exact proposal
   ↓
Authorized reserved decisions review
~~~

# Scalability

Page indexed scoped reserved decisions records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior reserved decisions unchanged.

# Serialization

Versioned scope, DecisionRef, governed action and consent scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** July valuation cannot shift recorded ownership.
