# Ownership

This file owns the stable named acceptance cases for planned Banking contracts and compatibility with existing implementations. It does not certify their completion.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Current [integration balances](src/integration.rs) explicitly advertise a placeholder source, not a provider balance. Current [reconciliation](src/reconciliation.rs) provides existing statement imports, matching and completion routes; preserve their public interfaces while adding qualified ambiguity, source-row identity and independent posting/settlement evidence. A feed status or internal reconciliation record does not certify externally settled funds.

- `src/bank_feed/mod.rs` (planned; not included yet) overlaps [bank_feed.rs](src/bank_feed.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/currency/mod.rs` (planned; not included yet) overlaps [currency.rs](src/currency.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/integration/mod.rs` (planned; not included yet) overlaps [integration.rs](src/integration.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/reconciliation/mod.rs` (planned; not included yet) overlaps [reconciliation.rs](src/reconciliation.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/relationship/mod.rs` (planned; not included yet) overlaps [relationship.rs](src/relationship.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Banking qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic accounts and connectors. No live bank call, funds instruction, trade, remittance, filing, posting or provider interaction.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

The fixture compares imported rows, matching decisions, settlement and posting as separate assertions. Scope mismatch must leave the owner lookup, connector and journal counters unchanged. All following cases remain proposed, and require scoped assertions at the named owner boundary.

## A

**NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage.

## B

**NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation.

## C

**NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis.

## D

**NotRun.** Two USD 30 statement rows share a reference; without independent distinguishing evidence no automatic choice is made. An existing accepted match prevents replay from assigning the same entry again.

## E

**NotRun.** A USD 5 bank fee is verified; candidate expense has no posted status until qualified receipt. Lose response after posting; lookup by original ID reconciles one receipt rather than a second posting.

## F

**NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted.

## G

**NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope.

## H

**NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts.

## J

**NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged.

## W

**NotRun.** Read 501 scoped fixture rows in pages with bounded resource use and exact matching coverage; cancellation reports partial rather than complete.
