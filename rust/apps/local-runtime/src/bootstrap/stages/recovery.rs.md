# Ownership

This file owns the recovery contract for Local Runtime `bootstrap/stages`. The planned target `src/bootstrap/stages/recovery.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 635.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. For recovery, preserve scoped original identity and verified checkpoints. Resolve uncertain writes via independent durable owner outcomes; recovered data does not confer current write authority.

# Integration

```text
approved profile configuration and local runtime context
   ↓
recovery
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L01](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L635) declares this planned module, not an active implementation. Extend [L01](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) using isolated synthetic fixtures only.

Resume interrupted startup by original staged installation identity. Directory scan cannot substitute for owner qualification or create a second staged Book.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
