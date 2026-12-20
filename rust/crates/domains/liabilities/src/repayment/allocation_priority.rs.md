<!-- Honor versioned allocation order without inventing charges; planned design only, no implementation claimed. -->

# Ownership

This file owns honor versioned allocation order without inventing charges for AllocationPolicyRef, eligible component set and receipt cut.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Unqualified components cannot consume coverage

# Integration

~~~text
Scoped AllocationPolicyRef, eligible component set and receipt cut
   ↓
Honor versioned allocation order without inventing charges
   ↓
Authorized allocation priority view
~~~

# Scalability

Page scoped allocation priority with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior allocation priority and scoped history.

# Serialization

Versioned scope, AllocationPolicyRef, eligible component set and receipt cut, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD240 is applied only under evidenced USD200/40 splits.
