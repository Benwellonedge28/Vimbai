<!-- Owner evidence for financial reads; planned design only, no implementation claimed. -->

# Ownership

This file owns eligibility rules for showing cached derivatives or seeking owner evidence.

# Does not own

This file does not own payment settlement, posting or access grants.

# Invariants

Cached Paid is not proof of settlement or entitlement, and freshness does not survive revocation.

# Integration

~~~text
Scoped read purpose and evidence
   ↓
Owner evidence for financial reads
   ↓
Authorized financial view
~~~

# Scalability

Validate scoped refs without scanning history.

# Determinism

Freeze policy and observed owner edition.

# Resource safety

Do not leak old labels to denied readers.

# Errors

OwnerEvidenceRequired and AccessRevoked differ.

# Serialization

Record display purpose, evidence status and edition.

# Testing

**Proposed; NotRun.** Cached Paid cannot authorize action after revocation; confirmed settlement needs the owner.
