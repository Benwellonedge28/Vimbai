<!-- Qualify benefits policy in human resources policies; planned design only, no implementation claimed. -->

# Ownership

This file owns benefits policy administrative evidence, qualification and original identity links in human resources policies.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. For benefits policy, verify active plan, covered participant, exact validity and minimum disclosure. Eligibility or deduction alone cannot establish coverage or provider receipt. Keep benefits policy status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped policies source references
   ↓
Qualify benefits policy in human resources policies
   ↓
Authorized human resources policies reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete benefits policy evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier benefits policy evidence untouched; never promote to a pass.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 Q, prove exactly the benefits policy input and qualification status. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation.
