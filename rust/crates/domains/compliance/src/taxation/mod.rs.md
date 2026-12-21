# Ownership

This file owns the taxation module surface contract for Compliance `taxation`. The planned target `src/taxation/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1384.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `indirect_tax_requirement.rs`, `payroll_tax_requirement.rs`, `tax_audit_reference.rs`, `tax_clearance_reference.rs`, `tax_compliance_assessment.rs`, `tax_compliance_profile.rs`, `tax_documentation_requirement.rs`, `tax_filing_deadline.rs`, `tax_payment_obligation_reference.rs`, `tax_registration_requirement.rs`, `tax_return_obligation.rs`, `transfer_pricing_requirement.rs`, `withholding_requirement.rs`. Importing them does not activate policy or perform an external action.

Expose registration, return, obligation, deadline, and evidence references without implying filing or payment.

# Integration

```text
qualified compliance observations and source owner facts
   ↓
taxation module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible taxation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A required return and USD10 obligation lack filing and receipt records; preserve both as unconfirmed.

Apply [P](../../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
