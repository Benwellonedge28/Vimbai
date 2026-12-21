<!-- Retain historical holder positions exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns retain historical holder positions exactly for HolderId, ClassEdition and recorded cutoff.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Correction uses successor view, not reordered old holders

# Integration

~~~text
Scoped HolderId, ClassEdition and recorded cutoff
   ↓
Retain historical holder positions exactly
   ↓
Authorized historical position review
~~~

# Scalability

Index scoped historical position at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior historical position unchanged.

# Serialization

Versioned scope, HolderId, ClassEdition and recorded cutoff, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** New mapping rejected cannot rewrite historic positions.
