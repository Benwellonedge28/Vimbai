<!-- Preserve source programme and restriction identities; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve source programme and restriction identities for GrantId, ProgrammeRef and restriction bundle edition.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

No grants enactment; mismatch blocks import

# Integration

~~~text
Scoped GrantId, ProgrammeRef and restriction bundle edition
   ↓
Preserve source programme and restriction identities
   ↓
Authorized grant register review
~~~

# Scalability

Index scoped grant register by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous grant register state.

# Serialization

Versioned scope, GrantId, ProgrammeRef and restriction bundle edition, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Same register count with changed restriction refuses cutover.
