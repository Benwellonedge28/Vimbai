# Ownership

This file owns synthetic schedule duration and declared resource constraint fixture for the projects/tests/scheduling test fixture contract. The exact planned path is identified at [`rust/crates/domains/projects/PROJECTS-DESIGN.md`](../../PROJECTS-DESIGN.md#L3653). It establishes a documentary contract and proposed qualification criterion, not current executable behavior.

# Does not own

This file does not own other domain source records, Common money/type semantics, ledger posting, policy authority, provider operations or real external actions. Preserve authoritative owner outcomes as opaque, scoped references; this specification does not create new production authority.

# Invariants

Fixture discriminator and expected observation: two tasks require same resource and 3+2 days; compare declared candidate schedule duration without real assignment. Any input must carry its declared owner scope and version. Unavailable owner evidence and partial observation cannot qualify as a complete result.

# Integration

```text
versioned synthetic projects observation and source references
   ↓
critical chain test fixture contract
   ↓
owner-qualified comparison or consumer result
```

The existing authoritative design in [`rust/crates/domains/projects/PROJECTS-DESIGN.md`](../../PROJECTS-DESIGN.md) controls semantic meaning; a proposed interface or expected outcome is not evidence of its execution.

# Scalability

No semantic limit is imposed on legitimate synthetic schedule duration and declared resource constraint fixture records. Constrain actual work via configured operational budgets, with explicit incompleteness or deferred work; never silently omit records to claim successful completion.

# Determinism

Pin the exact input data, scope, fixture edition, owner design revision and relevant interpretation profile. Equivalent input and the same evidence produce the same expected observations, retaining stable identities and sequence where semantically meaningful.

# Resource safety

Use safe Rust for implementation and synthetic scoped fixtures during qualification. Bound temporary work by configured budgets, release buffers after cancellation and keep previous complete observations separate from current incomplete results. No real record mutation, live provider operation or authority execution is part of this case.

# Errors

Classify the specific mismatch in the stated critical chain criterion as a failed observation comparison, not a synthetic success. Distinguish malformed input, incompatible revision, missing evidence, resource exhaustion and an interrupted comparison; unresolved owner outcomes remain unresolved. Preserve the original reference and non-sensitive diagnostic context.

# Serialization

Retain the schema and semantic profile revision, exact typed values, scoped input and owner references, expected observation kind, and outcome completeness. Preserve declared units or currency, exact numeric precision and explicit presence. Missing, invalid, explicit null and exact zero are distinct when applicable; do not infer capability from evidence references.

# Testing

**Proposed; NotRun.** two tasks require same resource and 3+2 days; compare declared candidate schedule duration without real assignment. Capture the exact expected and observed record set, version and error status independently. Compare repeated execution under the same fixture/profile and record Pass, Fail, Blocked or NotRun. No functional acceptance or benchmark execution is claimed.
