<!-- Describe method inputs and completeness rules; planned design only, no implementation claimed. -->

# Ownership

This file owns describe method inputs and completeness rules for AssessmentMethodEdition and requested survey basis.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Missing survey evidence leaves incompleteness rather than assurance

# Integration

~~~text
Scoped AssessmentMethodEdition and requested survey basis
   ↓
Describe method inputs and completeness rules
   ↓
Authorized assessment method review
~~~

# Scalability

Use indexed scoped assessment method reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior assessment method and history.

# Serialization

Versioned scope, AssessmentMethodEdition and requested survey basis, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Review with missing item stays incomplete.
