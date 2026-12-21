<!-- Store pending governance proposal only; planned design only, no implementation claimed. -->

# Ownership

This file owns store pending governance proposal only for ProposalOp, target effective date and scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Proposed action cannot change rights until independently qualified

# Integration

~~~text
Scoped ProposalOp, target effective date and scope
   ↓
Store pending governance proposal only
   ↓
Authorized decision proposal review
~~~

# Scalability

Page indexed scoped decision proposal records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior decision proposal unchanged.

# Serialization

Versioned scope, ProposalOp, target effective date and scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** July proposal leaves June and July positions intact.
