<!-- Qualify agency reference in human resources recruitment / external recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns agency reference administrative evidence, qualification and original identity links in human resources recruitment / external recruitment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Bind independently authorized relationship and consent scope without collecting unnecessary agency contacts. Keep agency reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped recruitment / external recruitment source references
   ↓
Qualify agency reference in human resources recruitment / external recruitment
   ↓
Authorized human resources recruitment / external recruitment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete agency reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier agency reference evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-02: Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields. At Rev176 B, prove exactly the agency reference input and qualification status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
