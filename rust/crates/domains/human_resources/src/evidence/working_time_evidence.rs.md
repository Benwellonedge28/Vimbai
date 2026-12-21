<!-- Qualify working time evidence in human resources evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns working time evidence administrative evidence, qualification and original identity links in human resources evidence.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Working time evidence retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep working time evidence status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped evidence source references
   ↓
Qualify working time evidence in human resources evidence
   ↓
Authorized human resources evidence reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete working time evidence evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier working time evidence evidence untouched; never promote to a pass.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 Q, prove exactly the working time evidence input and qualification status. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation.
