# Ownership

This file owns the Ledger Services `offline_verification/mod` contract for authorized sync or accounting reader. Its source destination, `rust/crates/kernel/ledger-services/src/offline_verification/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:1017](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L1017).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose contextual local verification without adjudicating sync conflicts or granting offline posting authority.

Provisional local records cannot qualify as posted without matching durable owner evidence.

**File-specific invariant:** Offline verification facade retains original local record/cut and independently supplied owner outcome evidence only; it cannot grant authority, synchronize or activate writer. Exact local direct child records: local_scope.rs, local_history.rs, local_snapshot.rs, local_balance.rs, authority_reference.rs, confirmation_status.rs, pending_movements.rs, unsynchronised_history.rs, rejected_movements.rs, conflicting_history.rs, reconciliation_evidence.rs, portable_recovery_evidence.rs, verification_report.rs. Direct owner-local child contracts: `authority_reference.rs.md`, `confirmation_status.rs.md`, `conflicting_history.rs.md`, `local_balance.rs.md`, `local_history.rs.md`, `local_scope.rs.md`, `local_snapshot.rs.md`, `pending_movements.rs.md`, `portable_recovery_evidence.rs.md`, `reconciliation_evidence.rs.md`, `rejected_movements.rs.md`, `unsynchronised_history.rs.md`, `verification_report.rs.md`.

# Integration

```text
device-local records and independently issued owner confirmation
   ↓
rust/crates/kernel/ledger-services/src/offline_verification/mod.rs
   ↓
authorized sync or accounting reader
```

Logical typed contract: DeviceGeneration, LocalCut, OriginalOperation, Confirmation, CurrentScope. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped offline verification work. Store provisional suffix separately; bound resumption and release offline read handles on expiry. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Store provisional suffix separately; bound resumption and release offline read handles on expiry. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnavailableOwner, Pending, InvalidCurrentScope. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DeviceGeneration, LocalCut, OriginalOperation, Confirmation, CurrentScope. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LS97-04 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, lose connection after local save, restore on another device, and confirm only records with authoritative matching outcomes. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two mock local observations share label and amount, one contains only local receipt and other a matching supplied durable-owner result reference. Reader shows provisional versus receipt-linked states without posting.

Original acceptance trace: `LS97-04`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
