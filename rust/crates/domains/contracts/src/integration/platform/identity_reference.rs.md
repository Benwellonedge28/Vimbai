<!-- Identity proof is not authority; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for identity proof is not authority.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

authenticated identity and scoped current Book grant evaluated separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Identity proof is not authority
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Valid actor with expired or wrong Book policy denied
