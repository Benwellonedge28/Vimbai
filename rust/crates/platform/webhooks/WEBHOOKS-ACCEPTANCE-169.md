# Ownership

This file owns acceptance for 503 new Webhooks file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

[Legacy webhook dispatch](src/webhooks.rs) records a delivered label from a transport response. Keep that legacy view and preserve response evidence; the qualified path must represent transport status separately from receiver processing and domain effect.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Webhooks qualification and recovery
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

Use synthetic business events and an in-memory mock transport only. Distinguish mock HTTP acceptance from receiver application; pressure in one scope preserves durable pending rows and leaves the other scope unchanged. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## W01

**NotRun.** A destination approved for Book A is not eligible for Book B even if event names match; no business data is sent.

## W02

**NotRun.** One permitted event includes internal metadata outside the approved projection. Serialize only approved fields and keep immutable original event reference.

## W03

**NotRun.** A successful HTTP response arrives but no receiver processing receipt. Report transport accepted, not processed or posted.

## W04

**NotRun.** A reply is lost, then destination is revoked. Resolve original outcome without further dispatch; keep history and do not create a new delivery to bypass the revocation.

## W05

**NotRun.** Fill one tenant queue with synthetic messages. Record a scoped pressure outcome without erasing durable records or blocking another tenant; do not contact live recipients.
