# Ownership

This file owns the planned documentary façade of `src/actions/actuarial`. Exact source `rust/crates/application/automation-hands/src/actions/actuarial/mod.rs` appears in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 1007. Master tree direct child closure verified against composed preview:

- [prepare_actuarial_report.rs](prepare_actuarial_report.rs.md)
- [prepare_assumption_review.rs](prepare_assumption_review.rs.md)
- [request_actuarial_valuation.rs](request_actuarial_valuation.rs.md)
- [request_liability_projection.rs](request_liability_projection.rs.md)
- [request_longevity_analysis.rs](request_longevity_analysis.rs.md)
- [request_mortality_analysis.rs](request_mortality_analysis.rs.md)
- [request_probability_analysis.rs](request_probability_analysis.rs.md)
- [request_reserve_projection.rs](request_reserve_projection.rs.md)
- [request_sensitivity_analysis.rs](request_sensitivity_analysis.rs.md)
- [request_stress_scenario.rs](request_stress_scenario.rs.md)
- [submit_valuation_review.rs](submit_valuation_review.rs.md)

# Does not own

No runnable module, exports, privileges, business action or implementations are created. Each listed child retains its own request/result references and authoritative owner boundary. Do not replace the existing source layout.

# Invariants

Every exact direct child in the pinned design tree is present as a verified design companion. Documentary façade aggregation cannot qualify any action, convert missing result into success, or collapse distinct child evidence.

# Integration

```text
Automation Hands documentary child contracts
    ↓
src/actions/actuarial
    ↓
owner-specific request and result reference readers
```

# Scalability

No semantic limit is imposed on legitimate child record references. Process bounded work with explicit incomplete coverage.

# Determinism

Preserve stable action/child identities and recorded revisions; child ordering does not rewrite prior outcomes.

# Resource safety

Safe Rust only, no raw private data or live operational processing. Read bounded documentary references.

# Errors

A missing child, unresolved owner receipt, conflicting revision or unknown outcome is explicit and cannot imply completion.

# Serialization

No independent wire protocol. Child-specific typed references and statuses remain owned by approved contracts.

# Testing

Proposed EXT141-3341 (NotRun). Fixture: remove the verified direct-child companion prepare_actuarial_report.rs. Expected: documentary coverage check identifies exactly that missing canonical design and façade does not claim complete coverage; other children remain distinct and unchanged.
