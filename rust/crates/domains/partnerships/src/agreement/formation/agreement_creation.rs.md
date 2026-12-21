<!-- Capture proposed terms without adopting ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns capture proposed terms without adopting ownership for ProposalId, terms edition and consent scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

A proposed effective date cannot qualify transfer or title change

# Integration

~~~text
Scoped ProposalId, terms edition and consent scope
   ↓
Capture proposed terms without adopting ownership
   ↓
Authorized agreement creation review
~~~

# Scalability

Page indexed scoped agreement creation records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior agreement creation unchanged.

# Serialization

Versioned scope, ProposalId, terms edition and consent scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** July proposal absent approval leaves prior ledgers unchanged.
