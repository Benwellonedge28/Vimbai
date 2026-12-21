# Ownership

This file owns the cross book authority contract for Automation `security_integration`. The planned target `src/security_integration/cross_book_authority.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2286.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2286](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2286).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Qualify cross book authority against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

**File-specific invariant:** Cross-Book review metadata retains exact opaque source and target Book references and request edition plus independently provided decision reference. Mismatched pair does not qualify. Acceptance uses only inert synthetic records, never actual network, authority change, business effects, credentials or source migration.

# Integration

```text
current owned permission and human decision evidence
   ↓
cross book authority
   ↓
reviewed scoped action admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible cross book authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Mock review D1 concerns Book B1→B2 v1; requested effect B1→B3 v2. Report mismatched destination and revision, disclose no data and no action.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
