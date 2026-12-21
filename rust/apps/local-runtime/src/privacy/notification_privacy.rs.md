# Ownership

This file owns the notification privacy contract for Local Runtime `privacy`. The planned target `src/privacy/notification_privacy.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1598.

Exact repository placement verified against [pinned master](../../LOCAL-RUNTIME-DESIGN.md) line 1598 for `rust/apps/local-runtime/src/privacy/notification_privacy.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. For notification privacy, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

Reconciliation rule: Represent supplied notification presentation preference edition separately from notification delivery observation; configuration does not demonstrate delivery or visibility.

# Integration

```text
current identity and scoped authority decisions
   ↓
notification privacy
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible notification privacy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `IdentityUnverified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `instance_scope`, `book_id`, `authority_edition`, `decision_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare inert descriptors N1 labelled PreviewDisabled and N2 labelled Unspecified with delivery status NotRun; readback retains separate values and no notifications are created or sent.

Case trace: [l02](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l02).

Apply [L02](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
