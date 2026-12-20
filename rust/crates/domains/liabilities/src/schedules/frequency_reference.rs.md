<!-- Bind schedule to actual frequency category; planned design only, no implementation claimed. -->

# Ownership

This file owns bind schedule to actual frequency category for FrequencyRef, named contractual dates and evidence cut.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Explicit irregular terms override any inferred monthly view

# Integration

~~~text
Scoped FrequencyRef, named contractual dates and evidence cut
   ↓
Bind schedule to actual frequency category
   ↓
Authorized frequency reference view
~~~

# Scalability

Use bounded pages and a scoped frequency reference index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original frequency reference unchanged.

# Serialization

Versioned scope, FrequencyRef, named contractual dates and evidence cut, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** 150/250/600 schedule preserved without monthly assumption.
