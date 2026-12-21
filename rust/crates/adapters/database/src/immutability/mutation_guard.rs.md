# Ownership

This file owns mutation guard within the Database adapter’s immutability boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 1604 for `rust/crates/adapters/database/src/immutability/mutation_guard.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Reject update of committed effect even through generic administration path.

Reconciliation rule: Mutation report identifies proposed operation kind and original committed reference independently of outcome; a generic admin label cannot authorize modification.

# Integration

```text
Owner-qualified commitment and revision request
   ↓
Database immutability/mutation_guard
   ↓
Durable guarded record write
```

# Scalability

No semantic limit is imposed on qualified immutability records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for original record, revision lineage, operation scope, retention policy and owner decision. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic operation descriptors refer to a draft and committed record respectively. Keep original committed-reference status unchanged and refuse to mark it modified, no write or authority.

Case trace: [DATABASE-DESIGN.md](../../DATABASE-DESIGN.md) / DB93-04.

DB93-04 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
