# Ownership

This file owns the secret reference contract for Automation `privacy`. The planned target `src/privacy/secret_reference.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2313.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2313](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2313).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Record exact meaning and original owner of secret reference; plans, delivery acknowledgments and durable owner results are not interchangeable.

**File-specific invariant:** Confidential-reference metadata retains opaque classification marker and declared owner/schema edition only. It has no value, access path, lookup procedure, credential operation or capability. Acceptance uses only inert synthetic records, never actual network, authority change, business effects, credentials or source migration.

# Integration

```text
current owned permission and human decision evidence
   ↓
secret reference
   ↓
reviewed scoped action admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible secret reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Dummy identifier REF1/v1 marked confidential and REF1/v2 unknown classification: diagnostic projection returns only redacted classification metadata, never contents or resolution result.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
