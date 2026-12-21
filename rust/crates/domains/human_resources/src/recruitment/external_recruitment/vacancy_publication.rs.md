<!-- Qualify vacancy publication in human resources recruitment / external recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns vacancy publication administrative evidence, qualification and original identity links in human resources recruitment / external recruitment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Record approved edition and independent evidence of publication; no publish on draft alone. Keep vacancy publication status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped recruitment / external recruitment source references
   ↓
Qualify vacancy publication in human resources recruitment / external recruitment
   ↓
Authorized human resources recruitment / external recruitment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete vacancy publication evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier vacancy publication evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields. At Rev176 P, prove exactly the vacancy publication input and qualification status. A forecast calls for 11 filled positions while 9 appointments are qualified. Report 9 observed and 2 projected gap; missing attendance does not mean absence or cause adverse action.
