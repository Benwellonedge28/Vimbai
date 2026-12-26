# Commercial use cases: `src/commercial`

Design only. No Rust file named here exists and every test is **NotRun**. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Entry point for buying, selling, making and moving things.

## Rules

- Register each folder below in the master's order. Each has its own page.
- Most owners here are designed but have no code: catalogue, contracts, environmental, inventory, logistics, manufacturing, procurement, projects, sales and transport. Their use cases answer `CapabilityUnavailable` until the owner exists. Stock and purchase records that work today are in `domains/accounting` and `domains/payables`.
- Quantities belong to the operational owner and amounts to Accounting. A use case joins them; it never works one out from the other.

## Errors

None of its own.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| COM-01 | Sales has no code | Listed as unavailable with that reason |
