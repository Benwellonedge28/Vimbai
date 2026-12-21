# Ownership

This file owns the actuarial contract verification fixture for Compliance `tests/integration`. The planned target `tests/integration/actuarial_contract.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 3614.

Exact repository placement verified against pinned master line 3614; planned design only, not implementation evidence.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Use only authorized synthetic data and benign defensive tests; no attack reproduction, regulated external actions or notice submission. Require explicit test capability, exact expected outcomes and authorized scope. Use inert scoped fixtures and independent evidence for actuarial contract; report missing capability as NotRun or Blocked, not a pass.

Reconciliation rule: Compare only inert test-fixture identity, result schema edition and cited observation reference; do not calculate a benefit, assign a risk classification, or infer any independent assessment from the fixture registration.

# Integration

```text
inert scoped approved fixtures and independent evidence
   ↓
actuarial contract
   ↓
verification and readiness review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BackendUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Scope`, `ExpectedStatus`, `PolicyEdition`, `SourceReceipt`, `Backend`, `RunStatus`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One synthetic fixture identifies observation edition A and another identifies edition B with a missing proposed result. Require both fixture identities and distinct evidence coverage to survive a metadata round trip; the second fixture cannot be labelled Pass.

Apply [T](../../COMPLIANCE-ACCEPTANCE-162.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
