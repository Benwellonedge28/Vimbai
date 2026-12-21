# Ownership

This file owns the organisation members contract for Tenancy `membership/queries`. The planned target `src/membership/queries/organisation_members.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 603.


Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 603; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. For organisation members, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

Reconciliation rule: Organisation member listing returns permitted membership records at one identified source edition, not an undifferentiated cross-organisation roster.

# Integration

```text
current organisation membership and approved Book scope change
   ↓
organisation members
   ↓
access decision consumers and Book registry
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible organisation members work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): O1 has seven allowed synthetic member references, O2 has five. O1 listing returns seven exact IDs only, with no O2 metadata.

Apply [T02](../../../TENANCY-ACCEPTANCE-167.md#t02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
