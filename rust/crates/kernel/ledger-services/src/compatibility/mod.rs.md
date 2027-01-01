# Ownership

This file owns the Ledger Services `compatibility/mod` contract for authorized compatibility caller. Its source destination, `rust/crates/kernel/ledger-services/src/compatibility/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1123; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose legacy adapters only through named version and capability boundaries.

Legacy readability does not upgrade the evidence grade or silently select protected behavior.

Reconciliation rule: Compatibility facade exposes legacy response edition and qualified-result grade as independent metadata. Direct child contracts: `deprecation.rs`, `legacy_account_types.rs`, `legacy_accounts.rs`, `legacy_control_accounts.rs`, `legacy_double_entry.rs`, `legacy_error_types.rs`, `legacy_integrity.rs`, `legacy_name_resolution.rs`, `legacy_responses.rs`, `legacy_state_machine.rs`, `legacy_templates.rs`, `legacy_tolerances.rs`, `migration_requirements.rs`, `verification.rs`, `version_negotiation.rs`.

# Integration

```text
legacy request or stored record plus pinned adapter policy
   ↓
rust/crates/kernel/ledger-services/src/compatibility/mod.rs
   ↓
authorized compatibility caller
```

Logical typed contract: LegacyVersion, RawMeaning, MappedEdition, Grade, UnsupportedFields. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped compatibility work. Keep migration/shadow work bounded and preserve old readback on failure. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep migration/shadow work bounded and preserve old readback on failure. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnmappableLegacy, IncompatibleVersion, UnqualifiedOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with LegacyVersion, RawMeaning, MappedEdition, Grade, UnsupportedFields. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-07` (NotRun), exact verified owner master line 12338; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A legacy result remains readable but current observation incomplete; output both representations with distinct grade.

[LS97-07 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, compare golden legacy shape with a stronger request where required owner evidence is absent. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
