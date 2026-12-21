<!-- Preserve original terms and successor drafts; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original terms and successor drafts for AgreementId, authoritative edition and recorded cuts.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

No promoted successor absent approval receipt

# Integration

~~~text
Scoped AgreementId, authoritative edition and recorded cuts
   ↓
Preserve original terms and successor drafts
   ↓
Authorized agreement history review
~~~

# Scalability

Page indexed scoped agreement history records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior agreement history unchanged.

# Serialization

Versioned scope, AgreementId, authoritative edition and recorded cuts, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Old ownership link survives across dates.
