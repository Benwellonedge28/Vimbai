# Ownership

This file owns the recovery contract for Monetization `security/incidents`. The planned target `src/security/incidents/recovery.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1760.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1760](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1760).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. For recovery, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights.

**File-specific invariant:** Record-only boundary preserves original incident recovery-request reference and supplied recorded outcome/coverage metadata, no recovery execution. Supplied status and independent qualification are separate fields; neither catalogue listing nor fixture changes commercial entitlement, source record or financial state.

# Integration

```text
authorized commercial state and verified policy decisions
   ↓
recovery
   ↓
book-scoped diagnostics and acceptance owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M07](../../../MONETIZATION-ACCEPTANCE-168.md#m07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two dummy recovery descriptors share title but distinct original IDs and one lacks completion pointer. Report unknown status and no activation or restoration.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m07`. This is design qualification only; execution and owner acceptance remain NotRun.
