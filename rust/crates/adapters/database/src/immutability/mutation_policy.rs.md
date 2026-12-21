# Ownership

This file owns mutation policy within the Database adapter’s immutability boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 1600 for `rust/crates/adapters/database/src/immutability/mutation_policy.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Classify mutable drafts, versioned records and immutable committed evidence separately.

Reconciliation rule: Mutation policy catalogue distinguishes draft, versioned successor and immutable commitment classes; class label is not execution or independent approval.

# Integration

```text
Owner-qualified commitment and revision request
   ↓
Database immutability/mutation_policy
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

File-specific proposed acceptance (NotRun): Three inert descriptors have these distinct classes; a missing policy edition is unresolved. Preserve classes and no mutation or owner receipt.

Case trace: [DATABASE-DESIGN.md](../../DATABASE-DESIGN.md) / DB93-04.

DB93-04 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
