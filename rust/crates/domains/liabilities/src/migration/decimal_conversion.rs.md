<!-- Preserve source float displays as compatibility only; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve source float displays as compatibility only for OriginalValueEncoding and qualified exact Money proof.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Never reinterpret display float as authoritative value silently

# Integration

~~~text
Scoped OriginalValueEncoding and qualified exact Money proof
   ↓
Preserve source float displays as compatibility only
   ↓
Authorized decimal conversion review
~~~

# Scalability

Index scoped decimal conversion at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior decimal conversion and history.

# Serialization

Versioned scope, OriginalValueEncoding and qualified exact Money proof, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Legacy display unchanged and migration exactness status explicit.
