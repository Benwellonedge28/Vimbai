# examples/verify_portable_evidence.rs

## As built, 2027-01-01

An example of checking evidence brought from another system. Run with `cargo run -p vimbai-ledger-core --example verify_portable_evidence`. A bundle whose totals look right but that lacks the original record's evidence does not support the claim.

## The design

# Ownership

This file owns inert portable source evidence reference scope and completeness comparison for the kernel/ledger-core/examples example contract. The exact planned path is identified at [`rust/crates/kernel/ledger-core/LEDGER-DESIGN.md`](../LEDGER-DESIGN.md#L1983). It establishes a documentary contract and proposed qualification criterion, not current executable behavior.

# Does not own

This file does not own other domain source records, Common money/type semantics, ledger posting, policy authority, provider operations or real external actions. Preserve authoritative owner outcomes as opaque, scoped references; this specification does not create new production authority.

# Invariants

Fixture discriminator and expected observation: evidence descriptor carrying equal total but missing original source record reference remains unresolved. Any input must carry its declared owner scope and version. Unavailable owner evidence and partial observation cannot qualify as a complete result.

# Integration

```text
versioned synthetic kernel observation and source references
   ↓
verify portable evidence example contract
   ↓
owner-qualified comparison or consumer result
```

The existing authoritative design in [`rust/crates/kernel/ledger-core/LEDGER-DESIGN.md`](../LEDGER-DESIGN.md) controls semantic meaning; a proposed interface or expected outcome is not evidence of its execution.

# Scalability

No semantic limit is imposed on legitimate inert portable source evidence reference scope and completeness comparison records. Constrain actual work via configured operational budgets, with explicit incompleteness or deferred work; never silently omit records to claim successful completion.

# Determinism

Pin the exact input data, scope, fixture edition, owner design revision and relevant interpretation profile. Equivalent input and the same evidence produce the same expected observations, retaining stable identities and sequence where semantically meaningful.

# Resource safety

Use safe Rust for implementation and synthetic scoped fixtures during qualification. Bound temporary work by configured budgets, release buffers after cancellation and keep previous complete observations separate from current incomplete results. No real record mutation, live provider operation or authority execution is part of this case.

# Errors

Classify the specific mismatch in the stated verify portable evidence criterion as a failed observation comparison, not a synthetic success. Distinguish malformed input, incompatible revision, missing evidence, resource exhaustion and an interrupted comparison; unresolved owner outcomes remain unresolved. Preserve the original reference and non-sensitive diagnostic context.

# Serialization

Retain the schema and semantic profile revision, exact typed values, scoped input and owner references, expected observation kind, and outcome completeness. Preserve declared units or currency, exact numeric precision and explicit presence. Missing, invalid, explicit null and exact zero are distinct when applicable; do not infer capability from evidence references.

# Testing

**Proposed; NotRun.** evidence descriptor carrying equal total but missing original source record reference remains unresolved. Capture the exact expected and observed record set, version and error status independently. Compare repeated execution under the same fixture/profile and record Pass, Fail, Blocked or NotRun. No functional acceptance or benchmark execution is claimed.
