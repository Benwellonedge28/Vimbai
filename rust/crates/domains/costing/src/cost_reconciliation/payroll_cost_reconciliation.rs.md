<!-- Payroll-to-cost evidence read; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for payroll-to-cost evidence read.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualify owner source receipt and job scope; no payroll execution or postings

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Payroll-to-cost evidence read
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** Equal labor amount on wrong job doesn't reconcile; no durable posting proof
