<!-- Qualify hiring requirement in human resources recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns hiring requirement administrative evidence, qualification and original identity links in human resources recruitment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Use job-relevant explicit and reviewable criteria; missing evidence is not automatic rejection. Keep hiring requirement status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped recruitment source references
   ↓
Qualify hiring requirement in human resources recruitment
   ↓
Authorized human resources recruitment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete hiring requirement evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier hiring requirement evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields. At Rev176 B, prove exactly the hiring requirement input and qualification status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
