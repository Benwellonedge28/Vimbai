# Ownership

This file owns the security module surface contract for Multimodal `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2257.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:2257](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L2257).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. Expose only the mapped local interfaces: `capability_enforcement.rs`, `command_separation.rs`, `integrity_verification.rs`, `policy_bridge.rs`, `provider_authorisation.rs`, `replay_protection.rs`, `resource_protection.rs`, `sandboxing.rs`, `session_authorisation.rs`, `source_authorisation.rs`, `tenant_isolation.rs`, `threats/`, `untrusted_input.rs`. Importing starts neither processing nor financial effects.

**File-specific invariant:** Expose exactly these owner-local direct contracts: policy_bridge.rs, source_authorisation.rs, session_authorisation.rs, provider_authorisation.rs, capability_enforcement.rs, tenant_isolation.rs, untrusted_input.rs, command_separation.rs, sandboxing.rs, resource_protection.rs, replay_protection.rs, integrity_verification.rs, threats/mod.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `capability_enforcement.rs.md`, `command_separation.rs.md`, `integrity_verification.rs.md`, `policy_bridge.rs.md`, `provider_authorisation.rs.md`, `replay_protection.rs.md`, `resource_protection.rs.md`, `sandboxing.rs.md`, `session_authorisation.rs.md`, `source_authorisation.rs.md`, `tenant_isolation.rs.md`, `threats/mod.rs.md`, `untrusted_input.rs.md`.

# Integration

```text
authorized audience and redacted capture projection
   ↓
security module surface
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/security declares all 13 direct contracts except threats/mod.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m05`. This is design qualification only; execution and owner acceptance remain NotRun.
