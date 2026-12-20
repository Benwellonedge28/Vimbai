<!-- Operating summary cut; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for operating summary cut.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

all aggregates pin exact coverage and version; incomplete paging isn't complete summary

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Operating summary cut
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** 501 lines over two pages, canceled read incomplete
