# Ownership

This file owns the planned documentary façade of `src/actions/nonprofit`. Exact source `rust/crates/application/automation-hands/src/actions/nonprofit/mod.rs` appears in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 1321. Master tree direct child closure verified against composed preview:

- [prepare_donation_receipt.rs](prepare_donation_receipt.rs.md)
- [prepare_grant_report.rs](prepare_grant_report.rs.md)
- [prepare_membership_statement.rs](prepare_membership_statement.rs.md)
- [prepare_programme_report.rs](prepare_programme_report.rs.md)
- [prepare_restricted_fund_statement.rs](prepare_restricted_fund_statement.rs.md)
- [reconcile_grants.rs](reconcile_grants.rs.md)

# Does not own

No runnable module, exports, privileges, business action or implementations are created. Each listed child retains its own request/result references and authoritative owner boundary. Do not replace the existing source layout.

# Invariants

Every exact direct child in the pinned design tree is present as a verified design companion. Documentary façade aggregation cannot qualify any action, convert missing result into success, or collapse distinct child evidence.

# Integration

```text
Automation Hands documentary child contracts
    ↓
src/actions/nonprofit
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

Proposed EXT141-3565 (NotRun). Fixture: remove the verified direct-child companion prepare_donation_receipt.rs. Expected: documentary coverage check identifies exactly that missing canonical design and façade does not claim complete coverage; other children remain distinct and unchanged.
