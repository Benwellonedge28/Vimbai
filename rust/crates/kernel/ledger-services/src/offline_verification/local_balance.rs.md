<!-- Local Balance owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `offline_verification/local_balance` contract for authorized sync or accounting reader. The pinned owner design declares `src/offline_verification/local_balance.rs` at line 11091.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Report verified and provisional amounts separately with currency; do not combine them into a confirmed ledger balance. Provisional local records cannot qualify as posted without matching durable owner evidence.

# Integration

~~~text
device-local records and independently issued owner confirmation
   ↓
Local Balance owner evidence
   ↓
authorized sync or accounting reader
~~~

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

**Proposed; NotRun.** Given: An offline sale is locally saved and its upload accepted. Its original operation has no Core posting receipt, and the restored device lacks current writer authority. Expected: Retain provisional work and transport status; no posted label or writer authority. Reevaluate current scope before remote reads. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-01

Built in `local_balance.rs`. Tested by `work_not_yet_posted_stays_provisional`. The ledger kernel's own types are reused rather than made again.
