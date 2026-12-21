# Ownership

This file owns acceptance for 996 new Payments file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Existing [POS](src/pos.rs) stores per-device observations and avoids inventing a journal reference on sync. Legacy inventory reconciliation compares nothing; its zero discrepancies must not become qualified stock evidence. Preserve existing imports and response fields under compatibility controls. Only independently qualified evidence may establish card/other tender payment facts; no real payment execution or refund initiation is in scope.

- `rust/crates/domains/payments/src/pos/mod.rs.md` (planned; not present at the pinned draft head) overlaps [pos.rs](src/pos.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Payments qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic source records and inert providers. No live funds instructions, authorization, capture, remittance, collection action, financial posting or sending of notices.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

L: an inert synthetic receipt acknowledgment is not authorization or settlement and cannot cause provider action.

Pinned owner: `rust/crates/domains/payments/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## L

**NotRun.** Register a synthetic receipt source and record acknowledgement. It is still neither authorized payment nor settled and cannot invoke any provider action.

## M

**NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance.

## N

**NotRun.** A till reports USD 80 card acknowledgement and USD 20 cash observation; qualify only actual independent evidence for each tender. A local card or till status does not prove the combined USD 100 settled.

## P

**NotRun.** Gross USD 100 and evidenced USD 3 fee imply USD 97 provider net; without qualified settlement receipt keep net projected, and without applied allocation no invoice amount changes.

## Q

**NotRun.** USD 25 refund requested on an observed USD 100 receipt. Do not mark refunded until independent provider confirms, then record original-linked evidence once; invoice/ledger effects remain owner-controlled.

## R

**NotRun.** A terminal submits the same original transaction twice after power loss. Preserve one observation. Sync may succeed while inventory and external settlement remain unverified.

## S

**NotRun.** An approved evidence link references a ledger intent but reply has been lost. Verify the owner using original scoped operation before assigning posted; never resubmit as a new journal.

## T

**NotRun.** Commit payment observation and lose response. Retrying original ID yields original receipt, then same ID/different payload returns conflict. No extra observed or financial movement is recorded.

## U

**NotRun.** A report shows independently observed receipts and separately unconfirmed legacy settlement labels. Invalid scope returns no protected amounts or existence, and equal totals cannot override incorrect source links at cutover.
