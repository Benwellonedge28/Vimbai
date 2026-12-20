<!-- Interpret indicator comparison by Book policy; planned design only, no implementation claimed. -->

# Ownership

This file owns interpret indicator comparison by book policy for DirectionPolicyRevision and indicator scope.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Do not assume universal comparison direction

# Integration

~~~text
Scoped DirectionPolicyRevision and indicator scope
   ↓
Interpret indicator comparison by Book policy
   ↓
Authorized indicator direction review
~~~

# Scalability

Use indexed scoped indicator direction reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior indicator direction and history.

# Serialization

Versioned scope, DirectionPolicyRevision and indicator scope, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Equal exposure evaluated under two Book policies independently.
