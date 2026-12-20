<!-- Resolve term hierarchy at named historical cut; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve term hierarchy at named historical cut for AgreementRevision, competing clause refs and interpretation evidence.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Ambiguous priority cannot treat pending transfer as adopted

# Integration

~~~text
Scoped AgreementRevision, competing clause refs and interpretation evidence
   ↓
Resolve term hierarchy at named historical cut
   ↓
Authorized clause precedence review
~~~

# Scalability

Page indexed scoped clause precedence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior clause precedence unchanged.

# Serialization

Versioned scope, AgreementRevision, competing clause refs and interpretation evidence, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** July ownership stays prior pending consent.
