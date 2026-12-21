<!-- Use exact arithmetic from frozen register cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns use exact arithmetic from frozen register cuts for ClassUnitBasis, authorized and verified issued quantities.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Calculator input has no authority over share issuance

# Integration

~~~text
Scoped ClassUnitBasis, authorized and verified issued quantities
   ↓
Use exact arithmetic from frozen register cuts
   ↓
Authorized calculation provider review
~~~

# Scalability

Index scoped calculation provider at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior calculation provider unchanged.

# Serialization

Versioned scope, ClassUnitBasis, authorized and verified issued quantities, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** 100 minus 60 yields 40 without creating cash evidence.
