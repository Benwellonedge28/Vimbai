<!-- Scope documented usage separately from title; planned design only, no implementation claimed. -->

# Ownership

This file owns scope documented usage separately from title for RightRef, allowed object scope and effective date.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Usage authorization no power to transfer inherited units

# Integration

~~~text
Scoped RightRef, allowed object scope and effective date
   ↓
Scope documented usage separately from title
   ↓
Authorized usage rights review
~~~

# Scalability

Index scoped usage rights by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous usage rights state.

# Serialization

Versioned scope, RightRef, allowed object scope and effective date, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Title and usage evidence kept distinct for qualified subset.
