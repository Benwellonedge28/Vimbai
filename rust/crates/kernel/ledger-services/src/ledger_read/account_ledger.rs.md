# Ownership

This file owns account ledger within the Ledger Services’ ledger_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 356; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Filter by authorized account and selected currencies; don't infer full Book balance.

Reconciliation rule: Account-level view reports scope and included currencies directly, without inferring Book-level totals.

# Integration

```text
Qualified opening and movement cut
   ↓
Ledger Services ledger_read/account_ledger
   ↓
Ledger view and period reporting
```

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

## LS94-02-local-ledger-read-account-ledger-rs

New local acceptance (NotRun): Read account A with one USD line while B has EUR line; A result reports only A USD and no asserted Book-wide balance.


Historical reference LS94-02 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `account_ledger.rs`. Tested by `opening_movements_running_and_closing_agree`, `a_gap_leaves_no_closing_position`. The ledger kernel's own types are reused rather than made again.
