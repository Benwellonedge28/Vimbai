<!-- Qualify legacy leave quantity mapping in human resources compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy leave quantity mapping administrative evidence, qualification and original identity links in human resources compatibility.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Preserve exact original values, employee/plan IDs, time basis, historical coverage and all authoritative receipts. Reject ambiguous duration units, mismatched owner links and unknown IDs even with equal totals; leave old readers/writers qualified until controlled cutover. Keep legacy leave quantity mapping versioned and independently qualified. Reject conflicting alias or incompatible basis, without rewriting authoritative legacy records. Keep legacy leave quantity mapping status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped compatibility source references
   ↓
Qualify legacy leave quantity mapping in human resources compatibility
   ↓
Authorized human resources compatibility reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete legacy leave quantity mapping evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier legacy leave quantity mapping evidence untouched; never promote to a pass.

# Serialization

Version `LegacyId`, `Scope`, `SourceEdition`, `ExactOriginalValue`, `UnitBasis`, `MappingEdition`, `Cutoff`, `VerificationState`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 S, prove exactly the legacy leave quantity mapping input and qualification status. Two legacy balances of 1.75 are described with different or absent units. This does not prove equality; cutover blocks the ambiguous record and the legacy route remains active.
