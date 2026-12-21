# Ownership

This file owns the planned documentary façade of `src/actions/integrations`. Exact source `rust/crates/application/automation-hands/src/actions/integrations/mod.rs` appears in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 2929. Master tree direct child closure verified against composed preview:

- [export_approved_records.rs](export_approved_records.rs.md)
- [import_external_records.rs](import_external_records.rs.md)
- [process_external_observation.rs](process_external_observation.rs.md)
- [reconcile_external_operation.rs](reconcile_external_operation.rs.md)
- [request_external_verification.rs](request_external_verification.rs.md)
- [submit_approved_document.rs](submit_approved_document.rs.md)

# Does not own

No runnable module, exports, privileges, business action or implementations are created. Each listed child retains its own request/result references and authoritative owner boundary. Do not replace the existing source layout.

# Invariants

Every exact direct child in the pinned design tree is present as a verified design companion. Documentary façade aggregation cannot qualify any action, convert missing result into success, or collapse distinct child evidence.

# Integration

```text
Automation Hands documentary child contracts
    ↓
src/actions/integrations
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

Proposed EXT141-3483 (NotRun). Fixture: remove the verified direct-child companion export_approved_records.rs. Expected: documentary coverage check identifies exactly that missing canonical design and façade does not claim complete coverage; other children remain distinct and unchanged.
