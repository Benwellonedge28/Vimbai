# Ownership

This file owns the financial crime / anti bribery module surface contract for Compliance `financial_crime/anti_bribery`. The planned target `src/financial_crime/anti_bribery/mod.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 1356.

Exact owning design pin: [rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:1356](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md#L1356).

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `anti_bribery_assessment.rs`, `anti_bribery_requirement.rs`, `conflict_of_interest_reference.rs`, `corruption_incident_reference.rs`, `gifts_and_hospitality_requirement.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Compose externally supplied ordinary business requirement, observation and review-document metadata with independent status; no investigation, notification or enforcement. Direct owner-local child contracts: `anti_bribery_assessment.rs.md`, `anti_bribery_requirement.rs.md`, `conflict_of_interest_reference.rs.md`, `corruption_incident_reference.rs.md`, `gifts_and_hospitality_requirement.rs.md`.

# Integration

```text
qualified compliance observations and source owner facts
   ↓
financial crime / anti bribery module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible financial crime / anti bribery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P](../../../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Reader sees one conflict-review reference unresolved and one reviewed requirement document. Both retain separate status and no adverse or financial consequence.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
