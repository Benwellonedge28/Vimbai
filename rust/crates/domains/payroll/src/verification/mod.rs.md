# Ownership

This file owns exact owner-tree facade over independently defined child companions invariants.rs.md, input_verifier.rs.md, calculation_verifier.rs.md, remuneration_verifier.rs.md, deduction_verifier.rs.md, contribution_verifier.rs.md, cumulative_basis_verifier.rs.md, obligation_verifier.rs.md, financial_reference_verifier.rs.md, reconciliation_verifier.rs.md, deterministic_replay.rs.md, verification_result.rs.md for the payroll/src/verification design clarification. The exact planned path is identified at [`rust/crates/domains/payroll/PAYROLL-DESIGN.md`](../../PAYROLL-DESIGN.md#L3026). It establishes a documentary contract and proposed qualification criterion, not current executable behavior.

# Does not own

This file does not own other domain source records, Common money/type semantics, ledger posting, policy authority, provider operations or real external actions. Preserve authoritative owner outcomes as opaque, scoped references; this specification does not create new production authority.

# Invariants

Fixture discriminator and expected observation: Compare expected 12 child contract references with an observed set missing the final child; aggregate remains incomplete. Full set is qualified only against matching owner revision and independently passing child results. Any input must carry its declared owner scope and version. Unavailable owner evidence and partial observation cannot qualify as a complete result.

# Integration

```text
versioned synthetic payroll observation and source references
   ↓
mod design clarification
   ↓
owner-qualified comparison or consumer result
```

The existing authoritative design in [`rust/crates/domains/payroll/PAYROLL-DESIGN.md`](../../PAYROLL-DESIGN.md) controls semantic meaning; a proposed interface or expected outcome is not evidence of its execution.

# Scalability

No semantic limit is imposed on legitimate exact owner-tree facade over independently defined child companions invariants.rs.md, input_verifier.rs.md, calculation_verifier.rs.md, remuneration_verifier.rs.md, deduction_verifier.rs.md, contribution_verifier.rs.md, cumulative_basis_verifier.rs.md, obligation_verifier.rs.md, financial_reference_verifier.rs.md, reconciliation_verifier.rs.md, deterministic_replay.rs.md, verification_result.rs.md records. Constrain actual work via configured operational budgets, with explicit incompleteness or deferred work; never silently omit records to claim successful completion.

# Determinism

Pin the exact input data, scope, fixture edition, owner design revision and relevant interpretation profile. Equivalent input and the same evidence produce the same expected observations, retaining stable identities and sequence where semantically meaningful.

# Resource safety

Use safe Rust for implementation and synthetic scoped fixtures during qualification. Bound temporary work by configured budgets, release buffers after cancellation and keep previous complete observations separate from current incomplete results. No real record mutation, live provider operation or authority execution is part of this case.

# Errors

Classify the specific mismatch in the stated mod criterion as a failed observation comparison, not a synthetic success. Distinguish malformed input, incompatible revision, missing evidence, resource exhaustion and an interrupted comparison; unresolved owner outcomes remain unresolved. Preserve the original reference and non-sensitive diagnostic context.

# Serialization

Retain the schema and semantic profile revision, exact typed values, scoped input and owner references, expected observation kind, and outcome completeness. Preserve declared units or currency, exact numeric precision and explicit presence. Missing, invalid, explicit null and exact zero are distinct when applicable; do not infer capability from evidence references.

Child contract anchors: [`rust/crates/domains/payroll/src/verification/invariants.rs.md`](invariants.rs.md), [`rust/crates/domains/payroll/src/verification/input_verifier.rs.md`](input_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/calculation_verifier.rs.md`](calculation_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/remuneration_verifier.rs.md`](remuneration_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/deduction_verifier.rs.md`](deduction_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/contribution_verifier.rs.md`](contribution_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/cumulative_basis_verifier.rs.md`](cumulative_basis_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/obligation_verifier.rs.md`](obligation_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/financial_reference_verifier.rs.md`](financial_reference_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/reconciliation_verifier.rs.md`](reconciliation_verifier.rs.md), [`rust/crates/domains/payroll/src/verification/deterministic_replay.rs.md`](deterministic_replay.rs.md), [`rust/crates/domains/payroll/src/verification/verification_result.rs.md`](verification_result.rs.md).

# Testing

**Proposed; NotRun.** Compare expected 12 child contract references with an observed set missing the final child; aggregate remains incomplete. Full set is qualified only against matching owner revision and independently passing child results. Capture the exact expected and observed record set, version and error status independently. Compare repeated execution under the same fixture/profile and record Pass, Fail, Blocked or NotRun. No functional acceptance or benchmark execution is claimed.
