<!-- Record Verification; planned design only, no implementation claimed. -->

# Ownership

This file owns record verification within the Database adapter’s verification boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/verification/structural/record_verification.rs` at line 3043.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Verify exact scoped identity and canonical value coverage at same cut.

# Integration

~~~text
Pinned capability, fixtures and observed receipts
   ↓
Record Verification
   ↓
Conformance gates and operator
~~~

# Scalability

No semantic limit is imposed on qualified verification records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for profile, cut, measured guarantees, cases and evidence disposition. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Run checks only against fake and embedded store while hosted cases are disabled. Expected: Report hosted suite NotRun and keep hosted guarantees unqualified. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
