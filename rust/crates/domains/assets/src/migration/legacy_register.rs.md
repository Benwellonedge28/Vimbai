<!-- Cross-check legacy registers by stable identity; planned design only, no implementation claimed. -->

# Ownership

This file owns cross-check legacy registers by stable identity for LegacySourceCut and scoped asset/component mapping.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Do not accept totals as identity or overwrite legacy records

# Integration

~~~text
Scoped LegacySourceCut and scoped asset/component mapping
   ↓
Cross-check legacy registers by stable identity
   ↓
Authorized legacy register view
~~~

# Scalability

Use bounded pages and a scoped legacy register index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original legacy register unchanged.

# Serialization

Versioned scope, LegacySourceCut and scoped asset/component mapping, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Equal total with swapped component mappings fails migration.
