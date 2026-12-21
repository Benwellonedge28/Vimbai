# Ownership

This file owns the planned documentary façade of `src/descriptors`. Exact source `rust/crates/application/automation-hands/src/descriptors/mod.rs` appears in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 547. Master tree direct child closure verified against composed preview:

- [action_authority_descriptor.rs](action_authority_descriptor.rs.md)
- [action_category.rs](action_category.rs.md)
- [action_compatibility_descriptor.rs](action_compatibility_descriptor.rs.md)
- [action_dependency_descriptor.rs](action_dependency_descriptor.rs.md)
- [action_descriptor.rs](action_descriptor.rs.md)
- [action_effect_descriptor.rs](action_effect_descriptor.rs.md)
- [action_metadata.rs](action_metadata.rs.md)
- [action_output_descriptor.rs](action_output_descriptor.rs.md)
- [action_parameter_descriptor.rs](action_parameter_descriptor.rs.md)
- [action_recovery_descriptor.rs](action_recovery_descriptor.rs.md)
- [action_resource_descriptor.rs](action_resource_descriptor.rs.md)

# Does not own

No runnable module, exports, privileges, business action or implementations are created. Each listed child retains its own request/result references and authoritative owner boundary. Do not replace the existing source layout.

# Invariants

Every exact direct child in the pinned design tree is present as a verified design companion. Documentary façade aggregation cannot qualify any action, convert missing result into success, or collapse distinct child evidence.

# Integration

```text
Automation Hands documentary child contracts
    ↓
src/descriptors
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

Proposed EXT141-3872 (NotRun). Fixture: remove the verified direct-child companion action_authority_descriptor.rs. Expected: documentary coverage check identifies exactly that missing canonical design and façade does not claim complete coverage; other children remain distinct and unchanged.
