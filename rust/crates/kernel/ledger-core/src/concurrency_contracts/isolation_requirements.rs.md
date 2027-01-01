# src/concurrency_contracts/isolation_requirements.rs

## As built, 2027-01-01

The isolation a store must give each kind of work. Posting needs a serial order on the Book's tip; reading a report needs a snapshot that does not change underneath it.

| Rule | Where it is tested |
| --- | --- |
| Posting needs serial order and a report needs a steady snapshot | `posting_needs_serial_order_and_a_report_needs_a_steady_snapshot` in this file |

## The design

# Ownership

This file owns the Ledger Core `concurrency_contracts/isolation_requirements` contract for atomic posting or reversal executor. Its source destination, `rust/crates/kernel/ledger-core/src/concurrency_contracts/isolation_requirements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1222](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1222).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Name anomalies prohibited by the operation and verify actual backend behavior rather than configuration label.

Pure validation describes the required concurrent behavior; adapters actually enforce it.

**File-specific invariant:** Isolation contract descriptor names required anomaly exclusion and separately records backend test evidence; a configuration title is not verification.

# Integration

```text
expected owner state and adapter transaction evidence
   ↓
rust/crates/kernel/ledger-core/src/concurrency_contracts/isolation_requirements.rs
   ↓
atomic posting or reversal executor
```

Logical typed contract: ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped concurrency contracts work. Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleState, FenceMismatch, Conflict. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-09 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, race two consumers of a one-time effect and re-read actual durable results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two fake backend-evidence records both label isolation as serializable but one lacks a qualifying test reference; report one unresolved and do not promote its observed grade.

Original acceptance trace: `LC98-09`. This is design qualification only; execution and owner acceptance remain NotRun.
