<!-- Qualify renewal requirement in human resources training / mandatory training; planned design only, no implementation claimed. -->

# Ownership

This file owns renewal requirement administrative evidence, qualification and original identity links in human resources training / mandatory training.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Distinguish completed learning, independently verified credentials, performance assessments and human approval for assignment. Never auto-rank protected staff attributes, discipline, promote, or change role/pay/access from a signal. Preserve the applicable effective interval and owner edition for renewal requirement; new review must not rewrite earlier employment, eligibility or payroll history. Keep renewal requirement status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped training / mandatory training source references
   ↓
Qualify renewal requirement in human resources training / mandatory training
   ↓
Authorized human resources training / mandatory training reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete renewal requirement evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier renewal requirement evidence untouched; never promote to a pass.

# Serialization

Version `WorkerId`, `AssessmentId`, `QualificationRef`, `IssuerRef`, `Expiry`, `ReviewEdition`, `FeedbackScope`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 J, prove exactly the renewal requirement input and qualification status. A worker completes an internal training course but the role needs a separately verified unexpired credential. Do not mark the worker qualified until that evidence is supplied.
