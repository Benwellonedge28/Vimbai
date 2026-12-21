# Ownership

This file owns the enforcement authority contract for Compliance `regulatory_authorities`. The planned target `src/regulatory_authorities/enforcement_authority.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 491.

Exact planned placement: [pinned master](../../COMPLIANCE-DESIGN.md) at source line 491; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Pin qualified owner and effective edition for enforcement authority. A program label, simulated result or stale approval cannot settle legal meaning or create a grant.

Reconciliation rule: Registry metadata exposes the supplied authority descriptor identity and edition, without asserting jurisdiction, competence or legal applicability.

# Integration

```text
approved policy records and qualified institutional scope
   ↓
enforcement authority
   ↓
scoped obligation review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible enforcement authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two toy issuing-organization records share a display label but distinct IDs and editions; read both separately with no inferred legal role.

Apply [K](../../COMPLIANCE-ACCEPTANCE-162.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
