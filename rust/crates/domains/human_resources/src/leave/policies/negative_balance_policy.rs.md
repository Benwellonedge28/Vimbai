<!-- Qualify negative balance policy in human resources leave / policies; planned design only, no implementation claimed. -->

# Ownership

This file owns negative balance policy administrative evidence status, stable source links and retained decisions in human resources leave / policies.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Leave uses exact duration or qualified entitlement quantity, not Money. Separate requested, approved, reserved, consumed, cancelled and adjusted movements. Existing Payroll balances remain authoritative until reconciliation and approved cutover; no dual writes. Keep negative balance policy versioned and independently qualified. Reject conflicting alias or incompatible basis, without rewriting authoritative legacy records. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped leave / policies source references
   ↓
Qualify negative balance policy in human resources leave / policies
   ↓
Authorized human resources leave / policies reviewer
~~~

# Scalability

Page by the stable negative balance policy identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior negative balance policy readback state unchanged. Never infer a pass.

# Serialization

Version `EntitlementId`, `WorkerId`, `LeaveCategory`, `PolicyEdition`, `DurationUnit`, `MovementRef`, `Cutoff`, `BalanceStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 E, verify the exact negative balance policy evidence and independent status. With 2.50 days held, 0.75 days requested has no consumption effect. Approved consumption leaves 1.75 days; duplicate delivery leaves that value unchanged. Missing quantity is not zero.
