# Ownership

This file owns the prudential compliance assessment contract for Compliance `financial/prudential`. The planned target `src/financial/prudential/prudential_compliance_assessment.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 1303.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. For prudential compliance assessment, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

Assessment status must distinguish review completeness from an independently supplied outcome.

# Integration

```text
qualified compliance observations and source owner facts
   ↓
prudential compliance assessment
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible prudential compliance assessment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A review lists three needed evidence items but only two received; no compliance conclusion is presented.

Apply [P](../../../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
