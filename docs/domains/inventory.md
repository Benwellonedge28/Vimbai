# Inventory

How much of each thing a business has, in any unit it is bought or sold in.

Crate: `rust/crates/domains/inventory`

## What it owns

Items, the unit each is kept in, and its packages: a carton of twelve, a bag of 50 kilograms, a sack that is weighed each time. Stock comes in
and goes out in whatever unit people use, and Vimbai turns it into the unit of the item with the exact figures of the units crate. The
figure and the movement that changed it are written together, so nobody can sell more than there is. A movement is never changed; a mistake is
taken back with a second one. When a carton gets smaller, older movements keep what it held then.

## Services and addresses

| Service | Prefix |
| --- | --- |
| `inventory-service` | `/inventory` |

`/inventory/sync` and `/inventory/reconcile` are older addresses of the till, see [payments.md](payments.md). They are there for terminals
that send what they counted, and they do not change this register.

## What it does not own

What stock is worth, and every entry in the ledger. A movement posts nothing. A difference found in a count is still recorded in money at
`/accounting/stock-adjustments`, and a sale at the till or an invoice does not take stock down yet. Warehouses, batches, serial numbers and
reservations do not exist yet; the design of the crate has them for phase P23 of the roadmap.

## Tests

The crate tests units, packages, movements, a request sent twice, and eight people selling the last five items at the same moment.
The test `inventory_units_http` does it over HTTP: oil comes in by the drum and is sold by the bottle and by weight.
