# Ownership

This file owns acceptance for 1,197 new Reporting file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Existing [automation](src/automation.rs) returns Delivered when recipients are listed. Existing [distribution](src/distribution.rs) records Sent and may pick the first configured channel without provider evidence. Preserve historical records under legacy labels, but the qualified path may not use addressing or record creation to prove acceptance. Separate render, approval, issue, send, provider acceptance and independent delivery.

- `src/automation/mod.rs` (planned; not in the current draft) overlaps [automation.rs](src/automation.rs). Keep the flat root active, introduce children first and move the root only in a compatibility-tested change.
- `src/dashboards/mod.rs` (planned; not in the current draft) overlaps [dashboards.rs](src/dashboards.rs). Keep the flat root active, introduce children first and move the root only in a compatibility-tested change.
- `src/distribution/mod.rs` (planned; not in the current draft) overlaps [distribution.rs](src/distribution.rs). Keep the flat root active, introduce children first and move the root only in a compatibility-tested change.
- `src/reports/mod.rs` (planned; not in the current draft) overlaps [reports.rs](src/reports.rs). Keep the flat root active, introduce children first and move the root only in a compatibility-tested change.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Reporting qualification and recovery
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

An incomplete page sequence cannot establish verified output. Under H record two qualified recipient deliveries and one accepted-but-unconfirmed attempt, and never resend under a fresh identity solely because the acknowledgement is missing. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A

**NotRun.** A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance.

## B

**NotRun.** With 501 matching authorized records a complete result shows 501 across pages. If one page fails, output is partial, not zero and not a verified report.

## C

**NotRun.** USD 100 and EUR 100 remain a basket. With a qualified 1.20 USD/EUR quote and explicit view, report USD 220 alongside both originals; no converted figure rewrites source balances.

## D

**NotRun.** Reports compare USD 100 posted and USD 25 pending separately. Two equal-valued journals swapped across entities fail reconciliation even when totals balance.

## E

**NotRun.** A report shows 10 dispatched, 7 accepted and 3 pending. Dispatch does not create accepted quantities, revenue or published assurance.

## F

**NotRun.** Render exact 123456789012345678901.550001 under two display locales. Original exact data and source links remain unchanged; a protected field removed from display is also absent from export metadata.

## G

**NotRun.** Approve R1, change its content and attempt to issue R2. R1 cannot authorize R2 and remains readable unchanged to its permitted audience.

## H

**NotRun.** Three approved recipients yield two independently delivered receipts and one provider ACK. Show two delivered and one accepted-unconfirmed; retry original delivery ID without duplicate send.

## J

**NotRun.** A revoked user cannot obtain title/row count/body after caching. A verified digest on incomplete inputs still yields incomplete verification.

## K

**NotRun.** Duplicate event 7 updates once. Event 9 before 8 is incomplete, not a committed watermark of 9. An already issued report does not change after repair.

## L

**NotRun.** A prepared filing with successful schema validation remains Prepared; prior records last labelled Delivered by address alone remain historical unverified dispositions.
