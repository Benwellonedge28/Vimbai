<!-- Verify row-level repository correspondence; planned design only, no implementation claimed. -->

# Ownership

This file owns verify row-level repository correspondence for RepositoryCut, proposed records and scoped mappings.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Require per-position matches before publishing candidate cut

# Integration

~~~text
Scoped RepositoryCut, proposed records and scoped mappings
   ↓
Verify row-level repository correspondence
   ↓
Authorized repository review
~~~

# Scalability

Index scoped repository at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior repository unchanged.

# Serialization

Versioned scope, RepositoryCut, proposed records and scoped mappings, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Equal totals with different holder assignments block cutover.
