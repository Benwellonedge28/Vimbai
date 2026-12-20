<!-- Append correction using original allocation receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns append correction using original allocation receipt for AllocationOpId, approved correction ref and current mapping revision.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Do not overwrite prior member or repeat originally committed application

# Integration

~~~text
Scoped AllocationOpId, approved correction ref and current mapping revision
   ↓
Append correction using original allocation receipt
   ↓
Authorized correction review
~~~

# Scalability

Use indexed scoped correction reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior correction and history.

# Serialization

Versioned scope, AllocationOpId, approved correction ref and current mapping revision, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Wrong member mapping blocks an otherwise equal correction.
