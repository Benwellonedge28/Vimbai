<!-- Qualify performance policy in human resources policies; planned design only, no implementation claimed. -->

# Ownership

This file owns performance policy administrative evidence, qualification and original identity links in human resources policies.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Keep performance policy versioned and independently qualified. Reject conflicting alias or incompatible basis, without rewriting authoritative legacy records. Keep performance policy status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped policies source references
   ↓
Qualify performance policy in human resources policies
   ↓
Authorized human resources policies reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete performance policy evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier performance policy evidence untouched; never promote to a pass.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 Q, prove exactly the performance policy input and qualification status. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation.
