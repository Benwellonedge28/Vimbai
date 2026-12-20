<!-- Qualify cutover verification in human resources migration; planned design only, no implementation claimed. -->

# Ownership

This file owns cutover verification administrative evidence, qualification and original identity links in human resources migration.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Preserve exact original values, employee/plan IDs, time basis, historical coverage and all authoritative receipts. Reject ambiguous duration units, mismatched owner links and unknown IDs even with equal totals; leave old readers/writers qualified until controlled cutover. Cutover verification retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep cutover verification status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped migration source references
   ↓
Qualify cutover verification in human resources migration
   ↓
Authorized human resources migration reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete cutover verification evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier cutover verification evidence untouched; never promote to a pass.

# Serialization

Version `LegacyId`, `Scope`, `SourceEdition`, `ExactOriginalValue`, `UnitBasis`, `MappingEdition`, `Cutoff`, `VerificationState`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 S, prove exactly the cutover verification input and qualification status. Two legacy balances of 1.75 are described with different or absent units. This does not prove equality; cutover blocks the ambiguous record and the legacy route remains active.
