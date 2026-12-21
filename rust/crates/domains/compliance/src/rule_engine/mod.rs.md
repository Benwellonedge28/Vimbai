# Ownership

This file owns the rule engine module surface contract for Compliance `rule_engine`. The planned target `src/rule_engine/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 703.

Exact owning design pin: [rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:703](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md#L703).

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `compliance_rule.rs`, `conditions/`, `execution/`, `results/`, `rule_context.rs`, `rule_identity.rs`, `rule_input.rs`, `rule_output.rs`, `rule_registry.rs`, `rule_version.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** The rule engine facade only exposes the exact owner-master children (compliance_rule, rule_identity, rule_version, rule_registry, rule_context, rule_input, rule_output, conditions, execution, results); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `compliance_rule.rs.md`, `conditions/mod.rs.md`, `execution/mod.rs.md`, `results/mod.rs.md`, `rule_context.rs.md`, `rule_identity.rs.md`, `rule_input.rs.md`, `rule_output.rs.md`, `rule_registry.rs.md`, `rule_version.rs.md`.

# Integration

```text
approved control requirements and qualified observed tests
   ↓
rule engine module surface
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible rule engine module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L](../../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated rule engine contract fixture, enumerate exactly 10 direct child contracts (compliance_rule, rule_identity, rule_version, rule_registry, rule_context, rule_input, rule_output, conditions, execution, results); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
