# Ownership

This file owns acceptance for 724 new Notifications file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Existing [notifications](src/notifications.rs) stores one recipient-owned inbox copy per recipient, already marked sent, and keeps read/delete operations scoped to that copy. Keep that interface but qualify external dispatch and delivery separately; consent, quiet hours, private projections, retries and actions cannot reuse a historical allowance after revocation. Preserve the `prior delivery acceptance handoff` (planned; not in the current draft). This revision fills the remaining mapped gaps.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Notifications qualification and recovery
   ↓
authorized readers and independently qualified delivery evidence
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-recipient and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use no actual recipients, mail, webhooks, external contacts, regulatory submissions or financial effects.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Use an in-memory private inbox with two copies from the same notice. Verify distinct copy IDs and read or delete effects only on the selected copy; retain the held original. A disabled route neither substitutes nor contacts a recipient. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## K

**NotRun.** Migrate private inbox copies with original IDs and owner links. Legacy sent label remains visible in history but cannot become verified external delivery without separately backed evidence.

## L

**NotRun.** A template requiring an amount renders exact source value without changing it; a missing required argument blocks approval, and a private field excluded from the body is excluded from notifications and preview metadata.

## M

**NotRun.** A notice addressed to two people creates two scoped copies. Reading or deleting one does not update the other's state, and a hold prevents unauthorized disposition.

## N

**NotRun.** A notice spans a local clock change and is deferred under configured quiet hours. On resume recheck eligibility; a disabled email channel cannot be silently substituted.

## P

**NotRun.** An interruption leaves one scheduled digest pending. Resume original occurrence once and exclude a now-revoked report; duplicate trigger does not create a second send.

## Q

**NotRun.** An approval banner names a pending request. Selecting it only opens an authorized detail view; permission revoked in the meantime prevents state access or transition. No real process or message launched.

## R

**NotRun.** One fixture event enters twice; one scoped intent is recorded. A cross-scope revoked worker cannot resume the attempt, and partial provider telemetry cannot upgrade an accepted-unconfirmed label.
