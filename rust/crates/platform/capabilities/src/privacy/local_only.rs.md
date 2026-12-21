# Ownership

This file owns the local only contract for Capabilities `privacy`. The planned target `src/privacy/local_only.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2105.


Exact planned placement: [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2105; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For local only, pin the privacy record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Local-only designation stays attached to the original record kind and version; lack of local coverage remains explicit without substituting external data.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
local only
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible local only work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Local-only office note edition 2 is not loaded. Display unresolved local availability and no externally sourced record content.

Apply [C05](../../CAPABILITIES-ACCEPTANCE-168.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
