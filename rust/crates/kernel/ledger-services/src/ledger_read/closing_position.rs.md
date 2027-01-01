<!-- Closing Position; planned design only, no implementation claimed. -->

# Ownership

This file owns closing position within the Ledger Services’ ledger_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/ledger_read/closing_position.rs` at line 361.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Derive opening plus signed exact movement on compatible basis; expose missing coverage before presenting total.

# Integration

~~~text
Qualified opening and movement cut
   ↓
Closing Position
   ↓
Ledger view and period reporting
~~~

# Scalability

No semantic limit is imposed on qualified ledger_read records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for Book/account, opening cut, movement window, closing cut and coverage grade. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Opening balance and movements were retrieved at two incomparable checkpoints. Expected: Return mismatch, not a combined closing position; only a qualified matching cut may produce it. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `closing_position.rs`. The ledger kernel's own types are reused rather than made again.
