<!-- Record intake evidence decision with current authority; planned design only, no implementation claimed. -->

# Ownership

This file owns record intake evidence decision with current authority for DecisionOpId, condition basis and board grant revision.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Old signature cannot be recycled for changed decision

# Integration

~~~text
Scoped DecisionOpId, condition basis and board grant revision
   ↓
Record intake evidence decision with current authority
   ↓
Authorized acceptance decision review
~~~

# Scalability

Page indexed scoped acceptance decision records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior acceptance decision unchanged.

# Serialization

Versioned scope, DecisionOpId, condition basis and board grant revision, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked approver yields no accepted transition under new cut.
