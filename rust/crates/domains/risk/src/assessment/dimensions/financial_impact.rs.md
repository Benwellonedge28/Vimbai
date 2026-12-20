<!-- Keep unlike currency exposures separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep unlike currency exposures separate for ExposureCut, denomination and eligible FX basis.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Never use identity rate to merge exposure currencies

# Integration

~~~text
Scoped ExposureCut, denomination and eligible FX basis
   ↓
Keep unlike currency exposures separate
   ↓
Authorized financial impact review
~~~

# Scalability

Use indexed scoped financial impact reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior financial impact and history.

# Serialization

Versioned scope, ExposureCut, denomination and eligible FX basis, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD100 and EUR100 retain separate dimensions.
