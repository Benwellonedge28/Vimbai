# Ownership

This file owns the security integration module surface contract for Automation `security_integration`. The planned target `src/security_integration/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2277.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2277](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2277).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Expose mapped local interfaces: `action_authority.rs`, `activation_authority.rs`, `approval_authority.rs`, `authority_expiry.rs`, `authority_revalidation.rs`, `authority_revocation.rs`, `automation_resource_descriptor.rs`, `cross_book_authority.rs`, `delegated_authority.rs`, `execution_authority.rs`, `secret_access_reference.rs`, `security_decision_reference.rs`, `security_evidence.rs`, `workflow_access.rs`, `workflow_creation_authority.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly action_authority.rs, activation_authority.rs, approval_authority.rs, authority_expiry.rs, authority_revalidation.rs, authority_revocation.rs, automation_resource_descriptor.rs, cross_book_authority.rs, delegated_authority.rs, execution_authority.rs, secret_access_reference.rs, security_decision_reference.rs, security_evidence.rs, workflow_access.rs, workflow_creation_authority.rs. Opaque operation/decision evidence descriptors preserve exact source scope/revision independently of permission, actual keys or action. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `action_authority.rs.md`, `activation_authority.rs.md`, `approval_authority.rs.md`, `authority_expiry.rs.md`, `authority_revalidation.rs.md`, `authority_revocation.rs.md`, `automation_resource_descriptor.rs.md`, `cross_book_authority.rs.md`, `delegated_authority.rs.md`, `execution_authority.rs.md`, `secret_access_reference.rs.md`, `security_decision_reference.rs.md`, `security_evidence.rs.md`, `workflow_access.rs.md`, `workflow_creation_authority.rs.md`.

# Integration

```text
current owned permission and human decision evidence
   ↓
security integration module surface
   ↓
reviewed scoped action admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible security integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../AUTOMATION-ACCEPTANCE-163.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Action O1/v2 cites decision D1/v1; report mismatch and no grant or business effect, no material exposed.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
