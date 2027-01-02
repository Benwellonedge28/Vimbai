# tests/support/mod.rs

## As built, 2027-01-01

What the integration tests share: made-up entries built for a stated Book and fixture version.

## The design

# Ownership

This file owns exact owner-tree facade over independently defined child companions fixtures.rs.md, journals.rs.md, amounts.rs.md, policies.rs.md, snapshots.rs.md, histories.rs.md, checkpoints.rs.md, generators.rs.md, assertions.rs.md for the kernel/ledger-core/tests/support test fixture contract. The exact planned path is identified at [`rust/crates/kernel/ledger-core/LEDGER-DESIGN.md`](../../LEDGER-DESIGN.md#L1829). It establishes a documentary contract and proposed qualification criterion, not current executable behavior.

# Does not own

This file does not own other domain source records, Common money/type semantics, ledger posting, policy authority, provider operations or real external actions. Preserve authoritative owner outcomes as opaque, scoped references; this specification does not create new production authority.

# Invariants

Fixture discriminator and expected observation: Compare expected 9 child contract references with an observed set missing the final child; aggregate remains incomplete. Full set is qualified only against matching owner revision and independently passing child results. Any input must carry its declared owner scope and version. Unavailable owner evidence and partial observation cannot qualify as a complete result.

# Integration

```text
versioned synthetic kernel observation and source references
   ↓
mod test fixture contract
   ↓
owner-qualified comparison or consumer result
```

The existing authoritative design in [`rust/crates/kernel/ledger-core/LEDGER-DESIGN.md`](../../LEDGER-DESIGN.md) controls semantic meaning; a proposed interface or expected outcome is not evidence of its execution.

# Scalability

No semantic limit is imposed on legitimate exact owner-tree facade over independently defined child companions fixtures.rs.md, journals.rs.md, amounts.rs.md, policies.rs.md, snapshots.rs.md, histories.rs.md, checkpoints.rs.md, generators.rs.md, assertions.rs.md records. Constrain actual work via configured operational budgets, with explicit incompleteness or deferred work; never silently omit records to claim successful completion.

# Determinism

Pin the exact input data, scope, fixture edition, owner design revision and relevant interpretation profile. Equivalent input and the same evidence produce the same expected observations, retaining stable identities and sequence where semantically meaningful.

# Resource safety

Use safe Rust for implementation and synthetic scoped fixtures during qualification. Bound temporary work by configured budgets, release buffers after cancellation and keep previous complete observations separate from current incomplete results. No real record mutation, live provider operation or authority execution is part of this case.

# Errors

Classify the specific mismatch in the stated mod criterion as a failed observation comparison, not a synthetic success. Distinguish malformed input, incompatible revision, missing evidence, resource exhaustion and an interrupted comparison; unresolved owner outcomes remain unresolved. Preserve the original reference and non-sensitive diagnostic context.

# Serialization

Retain the schema and semantic profile revision, exact typed values, scoped input and owner references, expected observation kind, and outcome completeness. Preserve declared units or currency, exact numeric precision and explicit presence. Missing, invalid, explicit null and exact zero are distinct when applicable; do not infer capability from evidence references.

Child contract anchors: [`rust/crates/kernel/ledger-core/tests/support/fixtures.rs.md`](fixtures.rs.md), [`rust/crates/kernel/ledger-core/tests/support/journals.rs.md`](journals.rs.md), [`rust/crates/kernel/ledger-core/tests/support/amounts.rs.md`](amounts.rs.md), [`rust/crates/kernel/ledger-core/tests/support/policies.rs.md`](policies.rs.md), [`rust/crates/kernel/ledger-core/tests/support/snapshots.rs.md`](snapshots.rs.md), [`rust/crates/kernel/ledger-core/tests/support/histories.rs.md`](histories.rs.md), [`rust/crates/kernel/ledger-core/tests/support/checkpoints.rs.md`](checkpoints.rs.md), [`rust/crates/kernel/ledger-core/tests/support/generators.rs.md`](generators.rs.md), [`rust/crates/kernel/ledger-core/tests/support/assertions.rs.md`](assertions.rs.md).

# Testing

**Proposed; NotRun.** Compare expected 9 child contract references with an observed set missing the final child; aggregate remains incomplete. Full set is qualified only against matching owner revision and independently passing child results. Capture the exact expected and observed record set, version and error status independently. Compare repeated execution under the same fixture/profile and record Pass, Fail, Blocked or NotRun. No functional acceptance or benchmark execution is claimed.
