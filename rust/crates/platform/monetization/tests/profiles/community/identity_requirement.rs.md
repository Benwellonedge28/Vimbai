# Ownership

This file owns the identity requirement verification fixture for Monetization `tests/profiles/community`. The planned target `tests/profiles/community/identity_requirement.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 2337.

Exact repository placement verified against [pinned master](../../../MONETIZATION-DESIGN.md) line 2337 for `rust/crates/platform/monetization/tests/profiles/community/identity_requirement.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Use isolated synthetic identity requirement fixtures and check scoped outcomes plus no unintended owner changes. Timing or simulation does not qualify production.

Reconciliation rule: Community catalogue test cases describe a missing opaque subject reference explicitly, separately from subscription evidence.

# Integration

```text
authorized commercial state and verified policy decisions
   ↓
identity requirement
   ↓
book-scoped diagnostics and acceptance owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible identity requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two community records show the same plan edition; one omits its subject reference and the other has fixture subject U; a diagnostic must display missing vs present.

Case trace: [m07](../../../MONETIZATION-ACCEPTANCE-168.md#m07).

Apply [M07](../../../MONETIZATION-ACCEPTANCE-168.md#m07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
