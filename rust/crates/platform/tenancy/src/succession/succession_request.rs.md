# Ownership

This file owns the succession request contract for Tenancy `succession`. The planned target `src/succession/succession_request.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 728.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 728; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. For succession request, bind the succession record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: A succession request is a proposed ownership record with exact prior ownership reference and requested successor reference; request existence does not establish accepted ownership.

# Integration

```text
current organisation membership and approved Book scope change
   ↓
succession request
   ↓
access decision consumers and Book registry
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible succession request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture owner A holds recorded O1 ownership; pending request names B. Display A recorded and B proposed, no ownership change or Book permission implied.

Apply [T02](../../TENANCY-ACCEPTANCE-167.md#t02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
