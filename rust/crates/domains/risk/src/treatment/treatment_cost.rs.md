<!-- Report candidate treatment cost by denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns report candidate treatment cost by denomination for EstimateCut, exact currency and authorized conversion.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No summing unlike units or procurement effect

# Integration

~~~text
Scoped EstimateCut, exact currency and authorized conversion
   ↓
Report candidate treatment cost by denomination
   ↓
Authorized treatment cost review
~~~

# Scalability

Index scoped treatment cost at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original treatment cost state unchanged.

# Serialization

Versioned scope, EstimateCut, exact currency and authorized conversion, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 and EUR100 costs remain separate.
