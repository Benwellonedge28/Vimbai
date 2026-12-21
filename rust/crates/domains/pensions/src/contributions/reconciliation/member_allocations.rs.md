<!-- Match exact member receipt assignments; planned design only, no implementation claimed. -->

# Ownership

This file owns match exact member receipt assignments for Scoped member and qualified allocation edges.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Never compare aggregate totals alone

# Integration

~~~text
Scoped Scoped member and qualified allocation edges
   ↓
Match exact member receipt assignments
   ↓
Authorized member allocations review
~~~

# Scalability

Use indexed scoped member allocations reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior member allocations and history.

# Serialization

Versioned scope, Scoped member and qualified allocation edges, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Equal totals with member swap fail integration check.
