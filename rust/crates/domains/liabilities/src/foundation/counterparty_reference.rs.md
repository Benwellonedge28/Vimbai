<!-- Preserve scoped counterparty evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve scoped counterparty evidence for CounterpartyRef, Book and SupplierEvidenceRevision.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Same amount or same name does not qualify invoice linkage

# Integration

~~~text
Scoped CounterpartyRef, Book and SupplierEvidenceRevision
   ↓
Preserve scoped counterparty evidence
   ↓
Authorized counterparty reference view
~~~

# Scalability

Index scoped counterparty reference and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous counterparty reference unchanged.

# Serialization

Versioned scope, CounterpartyRef, Book and SupplierEvidenceRevision, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Wrong supplier USD80 does not reduce USD100 unbilled.
