<!-- Qualify direct ownership path segment; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify direct ownership path segment for DirectEdgeRef, issuer scope and denominator cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Segment must be admitted before path calculations

# Integration

~~~text
Scoped DirectEdgeRef, issuer scope and denominator cut
   ↓
Qualify direct ownership path segment
   ↓
Authorized direct ownership review
~~~

# Scalability

Index scoped direct ownership at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior direct ownership unchanged.

# Serialization

Versioned scope, DirectEdgeRef, issuer scope and denominator cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Two named half links are handled separately before combination.
