# crates/common/benches/allocation.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Times sharing an amount between 3 to 10,000 recipients, with the shares added up again.

Run it with `cargo bench -p vimbai_common --bench allocation`. Every answer is checked before it is timed. It prints the size, the time for one and the
memory the budget counted, on the computer it runs on. No limit is set, because none has been decided.

# Ownership

This file owns allocation residual conservation using declared fixture policy for the common/benches benchmark design. The exact planned path is identified at [`rust/crates/common/COMMON-DESIGN.md`](../COMMON-DESIGN.md#L461). It establishes a documentary contract and proposed qualification criterion, not current executable behavior.

# Does not own

This file does not own other domain source records, Common money/type semantics, ledger posting, policy authority, provider operations or real external actions. Preserve authoritative owner outcomes as opaque, scoped references; this specification does not create new production authority.

# Invariants

Fixture discriminator and expected observation: Partition USD0.05 across three equal weights; allocated amounts sum USD0.05 after explicit residual treatment. Any input must carry its declared owner scope and version. Unavailable owner evidence and partial observation cannot qualify as a complete result.

# Integration

```text
versioned synthetic common observation and source references
   ↓
allocation benchmark design
   ↓
owner-qualified comparison or consumer result
```

The existing authoritative design in [`rust/crates/common/COMMON-DESIGN.md`](../COMMON-DESIGN.md) controls semantic meaning; a proposed interface or expected outcome is not evidence of its execution.

# Scalability

No semantic limit is imposed on legitimate allocation residual conservation using declared fixture policy records. Constrain actual work via configured operational budgets, with explicit incompleteness or deferred work; never silently omit records to claim successful completion.

# Determinism

Pin the exact input data, scope, fixture edition, owner design revision and relevant interpretation profile. Equivalent input and the same evidence produce the same expected observations, retaining stable identities and sequence where semantically meaningful.

# Resource safety

Use safe Rust for implementation and synthetic scoped fixtures during qualification. Bound temporary work by configured budgets, release buffers after cancellation and keep previous complete observations separate from current incomplete results. No real record mutation, live provider operation or authority execution is part of this case.

# Errors

Classify the specific mismatch in the stated allocation criterion as a failed observation comparison, not a synthetic success. Distinguish malformed input, incompatible revision, missing evidence, resource exhaustion and an interrupted comparison; unresolved owner outcomes remain unresolved. Preserve the original reference and non-sensitive diagnostic context.

# Serialization

Retain the schema and semantic profile revision, exact typed values, scoped input and owner references, expected observation kind, and outcome completeness. Preserve declared units or currency, exact numeric precision and explicit presence. Missing, invalid, explicit null and exact zero are distinct when applicable; do not infer capability from evidence references.

# Testing

**Proposed; NotRun.** Partition USD0.05 across three equal weights; allocated amounts sum USD0.05 after explicit residual treatment. Capture the exact expected and observed record set, version and error status independently. Compare repeated execution under the same fixture/profile and record Pass, Fail, Blocked or NotRun. No functional acceptance or benchmark execution is claimed.
