<!-- Version asset category terms; planned design only, no implementation claimed. -->

# Ownership

This file owns version asset category terms for TaxonomyRevision and scoped category keys.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Class labels never prove legal ownership

# Integration

~~~text
Scoped TaxonomyRevision and scoped category keys
   ↓
Version asset category terms
   ↓
Authorized taxonomy view
~~~

# Scalability

Index scoped taxonomy and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous taxonomy unchanged.

# Serialization

Versioned scope, TaxonomyRevision and scoped category keys, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** One category can apply to both separately keyed records.
