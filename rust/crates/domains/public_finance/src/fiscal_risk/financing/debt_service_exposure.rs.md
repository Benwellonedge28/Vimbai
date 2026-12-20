<!-- Debt counterparty proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for debt counterparty proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require correct debt origin/institution and scoped counterparty, not headline obligation amount

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Debt counterparty proof
   ↓
Authorized Public Finance administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective cut and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** A loan mapped to wrong party cannot support consolidation even at same total
