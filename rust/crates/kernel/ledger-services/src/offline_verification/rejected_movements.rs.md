# Ownership

This file owns the Ledger Services `offline_verification/rejected_movements` contract for authorized sync or accounting reader. Its source destination, `rust/crates/kernel/ledger-services/src/offline_verification/rejected_movements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1026; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Keep rejection and original safe-to-show intent as separate evidence; negative sync outcome does not reverse a committed effect.

Provisional local records cannot qualify as posted without matching durable owner evidence.

Reconciliation rule: Rejected movement metadata preserves original request descriptor and observed rejection reason independently.

# Integration

```text
device-local records and independently issued owner confirmation
   ↓
rust/crates/kernel/ledger-services/src/offline_verification/rejected_movements.rs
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

Historical named case `LS97-04` (NotRun), exact verified owner master line 12332; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic rejected observation references request R and category E; read both without converting into completed posting.

[LS97-04 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, lose connection after local save, restore on another device, and confirm only records with authoritative matching outcomes. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `rejected_movements.rs`. The ledger kernel's own types are reused rather than made again.
