# Ownership

This file owns the device replacement contract for Local Runtime `device`. The planned target `src/device/device_replacement.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 733.


Exact planned placement: [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 733; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. For device replacement, bind deployment profile and independent observed status, with explicit unknown and unsupported outcomes. Registration without readiness or authority never grants a safe effect.

Reconciliation rule: Replacement-request descriptor retains both predecessor and proposed replacement reference without overwriting history.

# Integration

```text
approved profile configuration and local runtime context
   ↓
device replacement
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible device replacement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture device D3 replaced by proposed D4; display D3 existing and D4 proposed, preserve D3 history.

Apply [L01](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
