# Ownership

This file owns the employment module surface contract for Compliance `employment`. The planned target `src/employment/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1566.

Exact owning design pin: [rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:1566](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md#L1566).

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `employee_benefit_requirement.rs`, `employee_record_requirement.rs`, `employment_compliance_assessment.rs`, `employment_compliance_profile.rs`, `employment_contract_requirement.rs`, `employment_reporting_requirement.rs`, `leave_requirement.rs`, `minimum_wage_requirement.rs`, `overtime_requirement.rs`, `pension_contribution_requirement.rs`, `working_time_requirement.rs`, `workplace_safety_requirement.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** The employment facade only exposes the exact owner-master children (employment_compliance_profile, employment_contract_requirement, minimum_wage_requirement, working_time_requirement, overtime_requirement, leave_requirement, employee_benefit_requirement, pension_contribution_requirement, workplace_safety_requirement, employee_record_requirement, employment_reporting_requirement, employment_compliance_assessment); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `employee_benefit_requirement.rs.md`, `employee_record_requirement.rs.md`, `employment_compliance_assessment.rs.md`, `employment_compliance_profile.rs.md`, `employment_contract_requirement.rs.md`, `employment_reporting_requirement.rs.md`, `leave_requirement.rs.md`, `minimum_wage_requirement.rs.md`, `overtime_requirement.rs.md`, `pension_contribution_requirement.rs.md`, `working_time_requirement.rs.md`, `workplace_safety_requirement.rs.md`.

# Integration

```text
qualified compliance observations and source owner facts
   ↓
employment module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible employment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P](../../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated employment contract fixture, enumerate exactly 12 direct child contracts (employment_compliance_profile, employment_contract_requirement, minimum_wage_requirement, working_time_requirement, overtime_requirement, leave_requirement, employee_benefit_requirement, pension_contribution_requirement, workplace_safety_requirement, employee_record_requirement, employment_reporting_requirement, employment_compliance_assessment); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
