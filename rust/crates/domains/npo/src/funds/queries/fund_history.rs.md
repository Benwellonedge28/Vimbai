<!-- Read immutable prior restriction editions; planned design only, no implementation claimed. -->

# Ownership

This file owns read immutable prior restriction editions for FundId, HistoricCut and restriction provenance.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Failed migration does not rewrite original history

# Integration

~~~text
Scoped FundId, HistoricCut and restriction provenance
   ↓
Read immutable prior restriction editions
   ↓
Authorized fund history review
~~~

# Scalability

Index scoped fund history at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior fund history unchanged.

# Serialization

Versioned scope, FundId, HistoricCut and restriction provenance, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Original mapping remains readable after rejected replacement.
