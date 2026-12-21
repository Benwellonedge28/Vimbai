<!-- Read dated decisions independently of current authority; planned design only, no implementation claimed. -->

# Ownership

This file owns read dated decisions independently of current authority for DecisionRef, recorded cut and governing profile.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Past successful approval not present authorization

# Integration

~~~text
Scoped DecisionRef, recorded cut and governing profile
   ↓
Read dated decisions independently of current authority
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

Versioned scope, DecisionRef, recorded cut and governing profile, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Old report still shows original decision after revocation.
