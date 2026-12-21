# Ownership

This file owns documentary façade coverage for `trade_compliance` at exact master `rust/crates/domains/trade/TRADE-DESIGN.md` line 1747. Every pinned direct child now has a documentary companion in composed preview:

- [anti_bribery_reference.rs](anti_bribery_reference.rs.md)
- [assessment_request.rs](assessment_request.rs.md)
- [compliance_context.rs](compliance_context.rs.md)
- [decision_reference.rs](decision_reference.rs.md)
- [due_diligence_reference.rs](due_diligence_reference.rs.md)
- [exceptions.rs](exceptions.rs.md)
- [export_control_reference.rs](export_control_reference.rs.md)
- [remediation.rs](remediation.rs.md)
- [requirements.rs](module-requirements.rs.md)
- [restricted_goods_reference.rs](restricted_goods_reference.rs.md)
- [revalidation.rs](revalidation.rs.md)
- [sanctions_screening_reference.rs](sanctions_screening_reference.rs.md)

# Does not own

No executable module declaration or source code, legal decisions, protective controls, risk policy, permission, payments, stock movement or financial commitments. Each child retains owner-specific evidence scope.

# Invariants

All canonical children remain independently tracked and preserve explicit result limitations. An incomplete child or missing owner receipt cannot establish full lifecycle, approval or financial-effect completion.

# Integration

```text
trade documentary child contracts
    ↓
trade_compliance
    ↓
owner result and evidence consumers
```

# Scalability

No semantic limit is imposed on legitimate scoped references. Bounded coverage inspection explicitly records incomplete scope.

# Determinism

Keep exact child paths, request/evidence identities and source revisions stable. Ordering or later source editions cannot rewrite results.

# Resource safety

Safe Rust, bounded synthetic read fixtures, no private data, live processing or external actions.

# Errors

Missing child coverage, conflicting revisions, unsupported scope and unknown owner result remain distinct.

# Serialization

No competing format; retain typed source IDs, versions, authority/evidence references, exact Common Money/units where applicable and owner outcome status.

# Testing

Proposed EXT144-TRADE-1747 (NotRun). Synthetic fixture: remove the companion anti_bribery_reference.rs.md. Expected: exact missing child path reported and façade coverage incomplete; all other child designs unchanged. No runtime implementation or legal/financial decision verified.
