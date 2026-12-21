# Ownership

This file owns composition of the Remediation interfaces declared at [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2532): `remediation_plan.rs`, `remediation_action.rs`, `action_owner_reference.rs`, `remediation_deadline.rs`, `remediation_milestone.rs`, `remediation_progress.rs`, `remediation_evidence.rs`, `management_assertion.rs`, `independent_verification.rs`, `effectiveness_retest.rs`, `residual_risk_reference.rs`, `risk_acceptance_reference.rs`, `remediation_closure.rs`.

# Does not own

This file does not own management execution, recommendations approval, risk acceptance decisions, financial settlement or posting, or implementation of its child procedures.

# Invariants

Expose only the declared roles at a frozen scope and evidence edition. Distinguish incomplete coverage, an observed negative result and an authorized final decision. An accepted Recommendation cannot fill a missing Remediation action or retest. Constructing or importing the facade has no effects.

# Integration

~~~text
qualified evidence references and Audit engagement scope
   ↓
Remediation facade
   ↓
explicitly invoked child procedures and scoped assurance results
~~~

# Scalability

No semantic limit is imposed on eligible evidence. Pass operation budgets, coverage and scoped cursors to procedures and surface incomplete reads.

# Determinism

Freeze engagement, Book, period, criteria edition and input revisions. Ordered same-scope replay produces the same typed result.

# Resource safety

Use Safe Rust, bounded evidence views, cooperative cancellation and scoped opaque references. Import or construction must not contact stores, providers or posting services.

# Errors

Distinguish missing child, missing owner evidence, incompatible scope and incomplete coverage. None qualifies success.

# Serialization

Import has no wire effect. Version request scope, Book, owner cut, source revision and distinct result tag per child. Keep confidential payloads with their qualified owners.

# Testing

**Proposed; NotRun.** Extend [L](../../AUDIT-ACCEPTANCE-150.md#l) with isolated synthetic evidence.

Compose exactly thirteen Remediation roles. Feed one scoped management completion claim and a failed independent retest; state remains open. Omit retest evidence in a second case and require Incomplete rather than treating Recommendation acceptance as approval to close.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.
