# Ownership

This file owns acceptance for 407 new Notifications file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Existing [notifications](src/notifications.rs) writes a recipient-owned inbox copy already labelled sent. Preserve existing inbox semantics and privacy; qualify future external delivery by recipient, approved channel and observed provider result. These contracts are limited to the selected generation, delivery, retry, audience and channel families; the rest of the planned Notifications inventory is not claimed complete.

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

With a fake provider, retain AcceptedUnconfirmed without a delivery receipt. A lost reply resolves the original attempt and preserves individual recipient outcomes; a blocked attempt cannot silently switch channels. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## M

**NotRun.** A qualified provider acknowledges one message but does not verify delivery. Keep AcceptedUnconfirmed; a stale or disabled fallback endpoint cannot be selected.

## N

**NotRun.** Commit a synthetic delivery attempt then lose reply. Resolve by original operation; report the exact provider state once without duplicate send. An expired intent remains expired rather than switching channel.

## P

**NotRun.** A recipient loses access after a report notification is staged. Cancel the send before disclosure, and do not reveal a title, attached history or recipient list. An authorized in-app inbox entry is not an external delivery.

## Q

**NotRun.** Fanout names three users; after qualifying all, one revocation before actual effect leaves two eligible and one blocked. Do not infer any delivery from generation.
