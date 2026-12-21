# Ownership

This file owns acceptance for 904 new Alerts file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

[Legacy alert transitions](src/alerts.rs) record a local acknowledged or resolved status and supplied time. Preserve old shapes; qualified review must distinguish local resolution declarations from independently verified corrective outcomes.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Alerts qualification and recovery
   ↓
scoped evidence and receiving domain owners
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No actual dispatch, live provider contacts, service probes, arbitrary execution or financial effects.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Use a fake threshold provider and mail sink. Missing observations stay Unknown and acknowledgement does not close an occurrence before the owner confirms correction. Duplicate occurrences and backpressure must not cause duplicate notifications or discard pending records. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A01

**NotRun.** Cash utilization source unavailable: status is unknown, not zero or safe. A verified applicable threshold later creates one scoped alert, not an automatic financial action.

## A02

**NotRun.** A user acknowledges a late-import alert. It becomes acknowledged but stays unresolved until the import owner confirms repaired processing.

## A03

**NotRun.** An offline restart repeats the same threshold event and suppresses another notification; one occurrence remains and both delivery attempts are traceable.

## A04

**NotRun.** The recipient is revoked after alert creation but before handoff, so no protected content is delivered; the alert remains recorded for authorized viewers.

## A05

**NotRun.** Two tenants have equal alert counts but one migration target points to another tenant. Block cutover and keep simulated metrics separate from observed events.

## A06

**NotRun.** A burst of 501 authorized alerts pauses at the configured operational budget; remaining alerts stay pending and are processed exactly once after resume.
