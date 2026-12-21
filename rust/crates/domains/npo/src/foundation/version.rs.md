<!-- Freeze NPO evidence editions; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze npo evidence editions for PriorEdition, candidate mapping and authority cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Changed restriction creates successor once qualified, not migration rewrite

# Integration

~~~text
Scoped PriorEdition, candidate mapping and authority cut
   ↓
Freeze NPO evidence editions
   ↓
Authorized version review
~~~

# Scalability

Index scoped version at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior version unchanged.

# Serialization

Versioned scope, PriorEdition, candidate mapping and authority cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Equal records with changed restriction cannot qualify.
