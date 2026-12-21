# Ownership

This file owns the authorisation module surface contract for Capabilities `authorisation`. The planned target `src/authorisation/mod.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1561.

Exact planned placement: [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1561; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. Expose the mapped local interfaces: `approval_reference.rs`, `decision_reference.rs`, `evidence.rs`, `freshness.rs`, `obligations.rs`, `requirement.rs`, `resolution.rs`, `scope_binding.rs`, `step_up_reference.rs`, `validation.rs`. Importing has no payment, authority, activation or execution side effects.

Reconciliation rule: The authorisation metadata facade composes independent requirement, decision, obligation and scope references without converting a listed capability into granted record permission. Direct child contracts: `approval_reference.rs`, `decision_reference.rs`, `evidence.rs`, `freshness.rs`, `obligations.rs`, `requirement.rs`, `resolution.rs`, `scope_binding.rs`, `step_up_reference.rs`, `validation.rs`.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
authorisation module surface
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible authorisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture capability C is visible, permission required, independent outcome denied and obligation review pending. Report each separately with no Book data and no new access grant.

Apply [C05](../../CAPABILITIES-ACCEPTANCE-168.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
