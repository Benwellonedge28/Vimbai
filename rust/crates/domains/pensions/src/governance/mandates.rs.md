<!-- Bind mandates narrowly to audience and purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns bind mandates narrowly to audience and purpose for MandateId, scope and effective window.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Mandate cannot authorize outside named programme

# Integration

~~~text
Scoped MandateId, scope and effective window
   ↓
Bind mandates narrowly to audience and purpose
   ↓
Authorized mandates review
~~~

# Scalability

Use indexed scoped mandates reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior mandates and history.

# Serialization

Versioned scope, MandateId, scope and effective window, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Expired mandate at send blocks release.
