# Ownership

This file owns the financial / markets module surface contract for Compliance `financial/markets`. The planned target `src/financial/markets/mod.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 1306.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `investor_protection_requirement.rs`, `market_compliance_evidence.rs`, `market_conduct_requirement.rs`, `market_disclosure_requirement.rs`, `securities_reporting_requirement.rs`. Importing them does not activate policy or perform an external action.

Report supplied requirement editions and supporting evidence as separate record sets without drawing market conclusions.

# Integration

```text
qualified compliance observations and source owner facts
   ↓
financial / markets module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible financial / markets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A reporting obligation references R1 but disclosure metadata is R2; preserve both and unresolved matching.

Apply [P](../../../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
