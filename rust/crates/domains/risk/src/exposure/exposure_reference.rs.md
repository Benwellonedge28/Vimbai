<!-- Validate exposure read scope and units; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exposure read scope and units for ExposureRef, cut and denominator.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Incompatible units can't merge

# Integration

~~~text
Scoped ExposureRef, cut and denominator
   ↓
Validate exposure read scope and units
   ↓
Authorized exposure reference review
~~~

# Scalability

Page indexed exposure reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exposure reference status and immutable history.

# Serialization

Versioned scope, ExposureRef, cut and denominator, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 USD/100 EUR separate.
