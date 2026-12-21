# Ownership

This file owns the conflicting requirements verification fixture for Compliance `tests/applicability`. The planned target `tests/applicability/conflicting_requirements.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at pinned source line 3527.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Use only authorized synthetic data and benign defensive tests; no attack reproduction, regulated external actions or notice submission. Require explicit test capability, exact expected outcomes and authorized scope. Use inert scoped fixtures and independent evidence for conflicting requirements; report missing capability as NotRun or Blocked, not a pass.

Conflicting pre-loaded owner records must block a consolidated handling result unless a qualified resolution explicitly selects scope and precedence.

# Integration

```text
inert scoped approved fixtures and independent evidence
   ↓
conflicting requirements
   ↓
verification and readiness review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible conflicting requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BackendUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Scope`, `ExpectedStatus`, `PolicyEdition`, `SourceReceipt`, `Backend`, `RunStatus`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Provide two approved internal policy records yielding incompatible review statuses for one exact scope. Verify conflict with both references; apply separately approved precedence and confirm only that named scope is resolved.

Original acceptance context: Apply [T](../../COMPLIANCE-ACCEPTANCE-162.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
