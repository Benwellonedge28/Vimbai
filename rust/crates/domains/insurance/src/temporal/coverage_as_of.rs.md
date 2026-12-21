<!-- Retrieve coverage at explicit bound cut only; planned design only, no implementation claimed. -->

# Ownership

This file owns retrieve coverage at explicit bound cut only for CoverageScope, policy edition and effective date.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Unbound quote not coverage at any cut

# Integration

~~~text
Scoped CoverageScope, policy edition and effective date
   ↓
Retrieve coverage at explicit bound cut only
   ↓
Authorized coverage as of review
~~~

# Scalability

Index scoped coverage as of at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing coverage as of and history.

# Serialization

Versioned scope, CoverageScope, policy edition and effective date, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Zero limits known; unknown unresolved.
