# Ownership

This file owns acceptance for 701 new Valuation file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Common Valuation is design-only. The existing [Finance discounting API](../../domains/finance/src/discounting.rs) and [Calculations capital valuation surface](../../calculations/capital_valuation/src/lib.rs) remain separate. Common Valuation qualifies inputs and measurement evidence; it does not replace pure numerical routines or recognize or post values.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Valuation qualification and recovery
   ↓
qualified observations and scoped downstream consumers
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live orders, financial transfers, private holdings or external requests.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

V02: without an eligible curve tenor or approved interpolation, keep valuation incomplete.

Pinned owner: `rust/crates/common/valuation/VALUATION-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## V01

**NotRun.** Two assets have the same assessed amount but different custodians and evidence; substitution is rejected.

## V02

**NotRun.** A discount curve has no permitted tenor covering one cash flow. Report incomplete unless explicit approved interpolation is supported; do not fabricate a discount rate.

## V03

**NotRun.** A downside scenario produces USD80 versus base USD100; both remain estimates, and neither creates a journal without a separately recognized event and receipt.

## V04

**NotRun.** A tagged stock classification and an asset quote refer to different units. Reject carryover and keep the existing measurement rather than converting without a qualified basis.

## V05

**NotRun.** A corrected observation arrives after the cutoff; reproducing the previous result uses the frozen old edition, while revaluation creates a new linked result.
