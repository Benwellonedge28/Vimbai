<!-- Retain reviewed decisions independently of release; planned design only, no implementation claimed. -->

# Ownership

This file owns retain reviewed decisions independently of release for DecisionId, report cut and current audience authorization.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Approving report generation does not grant perpetual disclosure

# Integration

~~~text
Scoped DecisionId, report cut and current audience authorization
   ↓
Retain reviewed decisions independently of release
   ↓
Authorized decision history review
~~~

# Scalability

Page indexed scoped decision history records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior decision history unchanged.

# Serialization

Versioned scope, DecisionId, report cut and current audience authorization, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked recipient sees neither report nor evidence details.
