<!-- Atomic Account Creation Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns atomic account creation binding within the Database adapter’s ledger_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/ledger_binding/accounts/atomic_account_creation_binding.rs` at line 1502.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Allow account creation together with append only if explicitly approved by the owner and supported by same store boundary.

# Integration

~~~text
Ledger owner validated operation
   ↓
Atomic Account Creation Binding
   ↓
Storage commitment and ledger owner lookup
~~~

# Scalability

No semantic limit is imposed on qualified ledger_binding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for Book, original journal operation, expected tip, accepted proof and persistence reference. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Two journal appends race on the same predecessor, and one committed response is lost. Expected: One qualified predecessor transition wins. Original-key lookup recovers the winner; no duplicated lines or receipt. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
