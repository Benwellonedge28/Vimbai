<!-- Verify consent without enacting transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns verify consent without enacting transfer for ConsentRef, approving partners and intent digest.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Incomplete or different terms proof leaves transfer unmoved

# Integration

~~~text
Scoped ConsentRef, approving partners and intent digest
   ↓
Verify consent without enacting transfer
   ↓
Authorized partner consent review
~~~

# Scalability

Page indexed scoped partner consent records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior partner consent unchanged.

# Serialization

Versioned scope, ConsentRef, approving partners and intent digest, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Missing consent with July value remains not adopted.
