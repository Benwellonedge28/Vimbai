<!-- Qualify entitlement revision in human resources leave / entitlements; planned design only, no implementation claimed. -->

# Ownership

This file owns entitlement revision administrative evidence, qualification and original identity links in human resources leave / entitlements.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Leave uses exact duration or qualified entitlement quantity, not Money. Separate requested, approved, reserved, consumed, cancelled and adjusted movements. Existing Payroll balances remain authoritative until reconciliation and approved cutover; no dual writes. Preserve the applicable effective interval and owner edition for entitlement revision; new review must not rewrite earlier employment, eligibility or payroll history. Keep entitlement revision status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped leave / entitlements source references
   ↓
Qualify entitlement revision in human resources leave / entitlements
   ↓
Authorized human resources leave / entitlements reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete entitlement revision evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier entitlement revision evidence untouched; never promote to a pass.

# Serialization

Version `EntitlementId`, `WorkerId`, `LeaveCategory`, `PolicyEdition`, `DurationUnit`, `MovementRef`, `Cutoff`, `BalanceStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 E, prove exactly the entitlement revision input and qualification status. With 2.50 days held, 0.75 days requested has no consumption effect. Approved consumption leaves 1.75 days; duplicate delivery leaves that value unchanged. Missing quantity is not zero.
