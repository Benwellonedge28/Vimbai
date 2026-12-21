# Ownership

This file owns the membership module surface contract for Tenancy `membership`. The planned target `src/membership/mod.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 571.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:571](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L571).

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. Expose only these mapped local interfaces: `lifecycle/`, `membership.rs`, `membership_id.rs`, `membership_registry.rs`, `membership_revision.rs`, `membership_role_reference.rs`, `membership_scope.rs`, `membership_status.rs`, `membership_validity.rs`, `operations/`, `queries/`, `validation/`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: lifecycle/mod.rs, membership.rs, membership_id.rs, membership_registry.rs, membership_revision.rs, membership_role_reference.rs, membership_scope.rs, membership_status.rs, membership_validity.rs, operations/mod.rs, queries/mod.rs, validation/mod.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `lifecycle/mod.rs.md`, `membership.rs.md`, `membership_id.rs.md`, `membership_registry.rs.md`, `membership_revision.rs.md`, `membership_role_reference.rs.md`, `membership_scope.rs.md`, `membership_status.rs.md`, `membership_validity.rs.md`, `operations/mod.rs.md`, `queries/mod.rs.md`, `validation/mod.rs.md`.

# Integration

```text
current organisation membership and approved Book scope change
   ↓
membership module surface
   ↓
access decision consumers and Book registry
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible membership module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [T02](../../TENANCY-ACCEPTANCE-167.md#t02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/membership expects all 12 direct children. Omit validation/mod.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/tenancy/TENANCY-ACCEPTANCE-167.md#t02`. This is design qualification only; execution and owner acceptance remain NotRun.
