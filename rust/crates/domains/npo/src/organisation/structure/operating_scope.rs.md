<!-- Restrict fund qualification to authorised scope; planned design only, no implementation claimed. -->

# Ownership

This file owns restrict fund qualification to authorised scope for OrganisationId, ProgrammeId and operating edition.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Do not use broad organisation mandate to ignore specific restriction

# Integration

~~~text
Scoped OrganisationId, ProgrammeId and operating edition
   ↓
Restrict fund qualification to authorised scope
   ↓
Authorized operating scope review
~~~

# Scalability

Index scoped operating scope at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior operating scope unchanged.

# Serialization

Versioned scope, OrganisationId, ProgrammeId and operating edition, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Programme B sees none available from Programme A restriction.
