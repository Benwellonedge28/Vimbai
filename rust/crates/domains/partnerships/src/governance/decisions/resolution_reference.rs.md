<!-- Match resolution to exact versioned action; planned design only, no implementation claimed. -->

# Ownership

This file owns match resolution to exact versioned action for ResolutionId, issue revision and admitted intent.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Resolution on different action does not qualify transfer

# Integration

~~~text
Scoped ResolutionId, issue revision and admitted intent
   ↓
Match resolution to exact versioned action
   ↓
Authorized resolution reference review
~~~

# Scalability

Page indexed scoped resolution reference records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior resolution reference unchanged.

# Serialization

Versioned scope, ResolutionId, issue revision and admitted intent, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Valuation resolution alone cannot establish changed ownership.
