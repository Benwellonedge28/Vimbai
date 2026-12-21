<!-- Database expression validation; planned design only, no implementation claimed. -->

# Ownership

This file owns expression validation within the Database adapter’s queries boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Validate operand types and limits before compiling plan; rejection does not run a partial query.

# Integration

~~~text
Authorized typed filter and read cut
   ↓
Database expression validation
   ↓
Backend query executor and qualified page
~~~

# Scalability

No semantic limit is imposed on qualified queries records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope, typed expression, schema revision, ordered keys, snapshot and completeness receipt. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-02: Given Sort typed decimal values 2 and 10 and try a query against a different Book. Expected: Return 2 before 10 and no cross-Book values. Unsupported collation is a typed refusal. Check the expression validation contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
