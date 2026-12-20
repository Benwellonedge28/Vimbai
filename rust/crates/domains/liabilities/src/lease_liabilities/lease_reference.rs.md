<!-- Preserve lease identity across term changes; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve lease identity across term changes for LeaseId, effective term revision and owner change.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Stable reference does not certify asset or financial effects

# Integration

~~~text
Scoped LeaseId, effective term revision and owner change
   ↓
Preserve lease identity across term changes
   ↓
Authorized lease reference view
~~~

# Scalability

Use bounded pages and a scoped lease reference index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original lease reference unchanged.

# Serialization

Versioned scope, LeaseId, effective term revision and owner change, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD1000 original basis remains associated after USD700 candidate.
