# Ownership

This file owns the local content visibility contract for Local Runtime `privacy`. The planned target `src/privacy/local_content_visibility.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1596.

Exact repository placement verified against [pinned master](../../LOCAL-RUNTIME-DESIGN.md) line 1596 for `rust/apps/local-runtime/src/privacy/local_content_visibility.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. For local content visibility, carry privacy data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Reconciliation rule: An inert visibility report preserves owner-supplied scope and observation edition, without revealing any actual document content or inferring eligibility from availability.

# Integration

```text
current identity and scoped authority decisions
   ↓
local content visibility
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible local content visibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `IdentityUnverified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `instance_scope`, `book_id`, `authority_edition`, `decision_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic references to opaque sample document D with supplied observations Visible and Unknown remain distinguishable without rendering or accessing D.

Case trace: [l02](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l02).

Apply [L02](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
