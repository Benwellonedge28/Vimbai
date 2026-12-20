<!-- Validate immutable claim input on replay; planned design only, no implementation claimed. -->

# Ownership

This file owns validate immutable claim input on replay for IntakeOpId, evidence revision and digest.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Changed beneficiary under same op conflicts promptly

# Integration

~~~text
Scoped IntakeOpId, evidence revision and digest
   ↓
Validate immutable claim input on replay
   ↓
Authorized intake validation review
~~~

# Scalability

Use indexed scoped intake validation reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior intake validation and history.

# Serialization

Versioned scope, IntakeOpId, evidence revision and digest, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Original admitted submission recovered after lost reply.
