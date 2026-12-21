# Ownership

This file owns the consumer protection module surface contract for Compliance `consumer_protection`. The planned target `src/consumer_protection/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1613.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `complaint_handling_requirement.rs`, `consumer_compliance_assessment.rs`, `consumer_contract_requirement.rs`, `consumer_protection_profile.rs`, `fair_treatment_requirement.rs`, `pricing_disclosure_requirement.rs`, `product_disclosure_requirement.rs`, `refund_requirement.rs`, `vulnerable_consumer_requirement.rs`. Importing them does not activate policy or perform an external action.

The facade calls only mapped administrative record views and preserves complaint, disclosure and refund evidence status separately.

# Integration

```text
qualified compliance observations and source owner facts
   ↓
consumer protection module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible consumer protection module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A complaint acknowledged and a refund policy present with missing receipt remain three separate statuses rather than a resolved complaint.

Apply [P](../../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
