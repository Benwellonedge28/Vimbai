<!-- Taxation disclosure scope contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the disclosure scope contract for Taxation `privacy`. The planned target `src/privacy/disclosure_scope.rs` appears in the pinned master at source line 2698.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Qualify disclosure scope under current purpose, scope and independent authority; minimize sensitive visible data and never infer consent or fulfillment from a cached status.

# Integration

~~~text
current scoped approved policy and original evidence
   ↓
Taxation disclosure scope contract
   ↓
authorized tax controls and review
~~~

# Scalability

No semantic limit is imposed on eligible disclosure scope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An organization has no loaded obligation snapshot. Do not report complete compliance from missing data. A revoked employee cannot retrieve names, taxpayer refs or stored amounts. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Reuse the display label of disclosure scope on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
