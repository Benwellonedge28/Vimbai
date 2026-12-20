<!-- Preserve instrument class lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve instrument class lineage for InstrumentId, ClassRevision and IssuerId.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Migrate only same exact issuer, class and holders

# Integration

~~~text
Scoped InstrumentId, ClassRevision and IssuerId
   ↓
Preserve instrument class lineage
   ↓
Authorized instrument review
~~~

# Scalability

Index scoped instrument at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior instrument unchanged.

# Serialization

Versioned scope, InstrumentId, ClassRevision and IssuerId, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Matching amounts under different class block admission.
