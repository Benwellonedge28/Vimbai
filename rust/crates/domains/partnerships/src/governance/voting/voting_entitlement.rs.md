<!-- Distinguish voting evidence and reader permission; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish voting evidence and reader permission for RightRef, eligible partner position and current scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Voting or economic status alone never allows Book access

# Integration

~~~text
Scoped RightRef, eligible partner position and current scope
   ↓
Distinguish voting evidence and reader permission
   ↓
Authorized voting entitlement review
~~~

# Scalability

Page indexed scoped voting entitlement records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior voting entitlement unchanged.

# Serialization

Versioned scope, RightRef, eligible partner position and current scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** 30 percent can be reported by permitted viewer while holder denied.
