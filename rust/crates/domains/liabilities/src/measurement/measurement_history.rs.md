<!-- Preserve lease measurement editions; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve lease measurement editions for LeaseRef, current basis and correction link.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Independent evidence required for original and candidate; preserve each version

# Integration

~~~text
Scoped LeaseRef, current basis and correction link
   ↓
Preserve lease measurement editions
   ↓
Authorized measurement history view
~~~

# Scalability

Index scoped measurement history and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous measurement history unchanged.

# Serialization

Versioned scope, LeaseRef, current basis and correction link, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD1000 earlier edition remains visible after USD700 candidate.
