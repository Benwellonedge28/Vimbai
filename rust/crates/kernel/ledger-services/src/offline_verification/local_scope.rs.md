# Ownership

This file owns the Ledger Services `offline_verification/local_scope` contract for authorized sync or accounting reader. Its source destination, `rust/crates/kernel/ledger-services/src/offline_verification/local_scope.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:1018](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L1018).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind device-local selection, Book and known authority position; local presence alone does not permit current protected reads.

Provisional local records cannot qualify as posted without matching durable owner evidence.

**File-specific invariant:** Local-scope observation descriptor preserves opaque original Book cut and device-local-selection metadata separate from independently supplied current review and outcome; no sync or access operation.

# Integration

```text
device-local records and independently issued owner confirmation
   ↓
rust/crates/kernel/ledger-services/src/offline_verification/local_scope.rs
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

**File-specific proposed acceptance (NotRun):** Two mock device-local selection records share label and counts but cite distinct Book cuts; reader retains independent metadata and leaves missing outcome provisional.

Original acceptance trace: `LS97-04`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `local_scope.rs`. The ledger kernel's own types are reused rather than made again.
