<!-- Admit duplicate-safe register batches; planned design only, no implementation claimed. -->

# Ownership

This file owns admit duplicate-safe register batches for BatchOpId and distinct scoped accession receipts.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Register receipt outcome remains separate from journal outcome

# Integration

~~~text
Scoped BatchOpId and distinct scoped accession receipts
   ↓
Admit duplicate-safe register batches
   ↓
Authorized bulk registration view
~~~

# Scalability

Index scoped bulk registration and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous bulk registration unchanged.

# Serialization

Versioned scope, BatchOpId and distinct scoped accession receipts, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Accepted assets add exactly once when reused after lost reply.
