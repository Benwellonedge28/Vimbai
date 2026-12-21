# Ownership

This file owns acceptance for 1,081 new Inventory file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Neither Inventory nor Catalogue has a Rust crate manifest at this pin; existing source owners keep their valid paths. [POS inventory endpoints](../payments/src/pos.rs) record a synchronization response and expose legacy zero discrepancies without comparing actual stock. Preserve that compatibility behavior, but it cannot become evidence of movement, count accuracy or acceptance. Use explicitly qualified Inventory receipts in new integrations. Catalogue owns definitions, Inventory controls stock, Costing supplies valuation basis, Accounting owns recognition, and Ledger Services verifies commitment.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Inventory qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic owned stock fixtures and catalogue records. No live stock moves, equipment operation, external order, financial posting or notice.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Preserve ordered, dispatched, arrived and accepted amounts separately. Case E applies the authorized negative two count delta to the current 13 units, leaving 11, instead of overwriting newer receipts with the observed cutoff count of eight. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## A

**NotRun.** Same barcode under two authorized catalogue editions and scopes must not merge two stock records. A warehouse rename preserves original location identity and past movements.

## B

**NotRun.** Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved.

## C

**NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting.

## D

**NotRun.** Ten owned eligible units with two competing requests for six. At most one succeeds. Three consigned units may be visible but never satisfy the owned-stock reservation.

## E

**NotRun.** Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8.

## F

**NotRun.** One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety.

## G

**NotRun.** A return of two units originally issued from a USD 3/unit layer restores USD 6 basis, not the current USD 4 price. The physical restoration does not itself post any journal.

## H

**NotRun.** A till reports synchronized sale and transported goods report delivered, but no Inventory acceptance receipt exists. Do not display moved stock, received inventory, or a ledger effect.

## J

**NotRun.** Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again.

## K

**NotRun.** Two warehouses with equal totals swap their lot IDs during test migration. Block cutover; no production change or cross-scope disclosure, and original confirmed stock remains available.
