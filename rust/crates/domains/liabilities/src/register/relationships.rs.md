<!-- Bind stable obligation relationships; planned design only, no implementation claimed. -->

# Ownership

This file owns bind stable obligation relationships for SourceEntityIds and stable target edge refs.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Compare original supplier edge independently of amount totals

# Integration

~~~text
Scoped SourceEntityIds and stable target edge refs
   ↓
Bind stable obligation relationships
   ↓
Authorized relationships view
~~~

# Scalability

Index scoped relationships and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous relationships unchanged.

# Serialization

Versioned scope, SourceEntityIds and stable target edge refs, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Swapped supplier identities block activation.
