# Ownership

This file owns the planned documentary façade of `src/compatibility`. Exact source `rust/crates/application/automation-hands/src/compatibility/mod.rs` appears in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 3050. Master tree direct child closure verified against composed preview:

- [compatibility_verification.rs](compatibility_verification.rs.md)
- [legacy_action_catalogue.rs](legacy_action_catalogue.rs.md)
- [legacy_action_request.rs](legacy_action_request.rs.md)
- [legacy_engine_actions.rs](legacy_engine_actions.rs.md)
- [legacy_installation.rs](legacy_installation.rs.md)
- [legacy_json_outcomes.rs](legacy_json_outcomes.rs.md)
- [legacy_json_parameters.rs](legacy_json_parameters.rs.md)
- [legacy_standard_rules.rs](legacy_standard_rules.rs.md)
- [legacy_step_handler.rs](legacy_step_handler.rs.md)
- [legacy_string_errors.rs](legacy_string_errors.rs.md)

# Does not own

No runnable module, exports, privileges, business action or implementations are created. Each listed child retains its own request/result references and authoritative owner boundary. Do not replace the existing source layout.

# Invariants

Every exact direct child in the pinned design tree is present as a verified design companion. Documentary façade aggregation cannot qualify any action, convert missing result into success, or collapse distinct child evidence.

# Integration

```text
Automation Hands documentary child contracts
    ↓
src/compatibility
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

Proposed EXT141-3780 (NotRun). Fixture: remove the verified direct-child companion compatibility_verification.rs. Expected: documentary coverage check identifies exactly that missing canonical design and façade does not claim complete coverage; other children remain distinct and unchanged.
