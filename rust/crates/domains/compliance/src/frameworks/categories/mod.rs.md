# Ownership

This file owns the frameworks / categories module surface contract for Compliance `frameworks/categories`. The planned target `src/frameworks/categories/mod.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 517.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Expose mapped local interfaces: `custom_framework.rs`, `environmental_framework.rs`, `financial_framework.rs`, `governance_framework.rs`, `industry_framework.rs`, `privacy_framework.rs`, `security_framework.rs`. Importing them does not activate policy or perform an external action.

A framework category is an administratively supplied classification, not proof of applicability.

# Integration

```text
approved policy records and qualified institutional scope
   ↓
frameworks / categories module surface
   ↓
scoped obligation review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible frameworks / categories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Framework F has a category label while applicability is absent; display missing applicability separately.

Apply [K](../../../COMPLIANCE-ACCEPTANCE-162.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
