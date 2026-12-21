# Ownership

This file owns Costing acceptance for 1,533 newly documented targets against `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and safe migration from the existing domain.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Preserve all existing APIs while introducing qualified routes. Existing [job_costing.rs](src/job_costing.rs) and [absorption.rs](src/absorption.rs) retrieve at most 500 rows before filtering. Existing [basis_apportionment.rs](src/basis_apportionment.rs) already conserves exact cost, so its replacement must keep that property while taking precision from versioned policy. Historic default-zero and duplicate-section behaviour in [statement.rs](src/statement.rs) must not be silently reused as evidence in qualified output. [lib.rs](../../calculations/cost_accounting/src/lib.rs) is the owner of existing pure formulas, not an invitation to duplicate them.

Eight target module roots overlap existing flat Rust files. Keep their current public paths active, introduce children beneath the flat modules, then (only if needed) move each flat root to its directory in one compatibility-tested change.

- `src/absorption/mod.rs` (planned; not included yet) replaces the layout of [absorption.rs](src/absorption.rs) only after compatibility qualification.
- `src/basis_apportionment/mod.rs` (planned; not included yet) replaces the layout of [basis_apportionment.rs](src/basis_apportionment.rs) only after compatibility qualification.
- `src/cost_calculations/mod.rs` (planned; not included yet) replaces the layout of [cost_calculations.rs](src/cost_calculations.rs) only after compatibility qualification.
- `src/cvp/mod.rs` (planned; not included yet) replaces the layout of [cvp.rs](src/cvp.rs) only after compatibility qualification.
- `src/job_costing/mod.rs` (planned; not included yet) replaces the layout of [job_costing.rs](src/job_costing.rs) only after compatibility qualification.
- `src/overhead_absorption/mod.rs` (planned; not included yet) replaces the layout of [overhead_absorption.rs](src/overhead_absorption.rs) only after compatibility qualification.
- `src/price_reduction/mod.rs` (planned; not included yet) replaces the layout of [price_reduction.rs](src/price_reduction.rs) only after compatibility qualification.
- `src/statement/mod.rs` (planned; not included yet) replaces the layout of [statement.rs](src/statement.rs) only after compatibility qualification.

# Integration

```text
repository-pinned source, isolated costing fixtures and qualified records
   ↓
Costing readiness and migration gates
   ↓
costing, Accounting and independent reconciliation
```

Implement scope/source identities first, then capture and persistence, exact calculation adapters, allocation/method families, reporting/handoffs and lastly migration/cutover. Cross-Book or offline effects remain authority-gated.

# Scalability

No semantic limit is imposed on eligible costing data. Prove scoped retrieval past 500, bounded memory and independent operation recovery without lost data.

# Determinism

Freeze original references, effective, approved method and policy editions, scopes, exact values and stable tie order.

# Resource safety

Use safe Rust and isolated synthetic records; do not execute payments, actual ledger posts or live changes. Recovery cases inspect qualified synthetic durable results only.

# Errors

Record Pass, Fail, Blocked and NotRun separately. Existing crate tests do not execute the proposed cases. No D4/production certification is granted.

# Serialization

Use exact Money strings, explicit currency and rate units, immutable original identities, scoped operation status and independent receipt kinds.

# Testing

Require exact quantities, units and underlying source identities before comparing projections. Compare pure calculation results independently from cost capture and durable posting; do not qualify on matching totals. All following cases remain proposed, and require scoped assertions at the named owner boundary.

## B

**NotRun.** Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it.

## C

**NotRun.** Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again.

## D

**NotRun.** A factory lease is fixed on the behaviour axis but indirect on traceability; applying one dimension must not replace the other or force an accounting treatment.

## E

**NotRun.** USD 100.01 with three equal weights at 2dp assigns 33.34, 33.34, 33.33 in stable recipient-ID order. A zero-total basis records UndefinedBasis and all USD 100.01 unassigned; a retry cannot allocate twice.

## F

**NotRun.** USD 84,000 over 28,000 machine-hours gives USD 3 per machine-hour and fully absorbs USD 84,000 at observed capacity; at zero hours the rate is undefined.

## G

**NotRun.** USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict.

## H

**NotRun.** An open job has USD 60 eligible cost. A late USD 15 authorized correction points to the closed run, preserves USD 60 history and supplies USD 75 on the new revision without repeating the original settlement.

## J

**NotRun.** 10 inputs with 7 completed, 2 closing WIP at 50%, 1 independently recorded loss reconcile to 10 physical units; the 2 WIP contribute 1 equivalent unit on the supplied basis, without stock write.

## K

**NotRun.** For seven units priced USD 12 actual vs USD 10 standard, the price component is USD 14 adverse under the fixture convention; changing the next period standard does not change the earlier result.

## L

**NotRun.** USD 80 fixed cost and USD 10 unit contribution break even at 8 units; with zero contribution and positive fixed cost the result is infeasible, not zero units or estimated success.

## M

**NotRun.** A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating.

## N

**NotRun.** Run the same qualified USD 20 source in two eligible profile fixtures with different report presentation. The presentation differs but source ID, exact input and ownership remain unchanged.

## P

**NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted.

## Q

**NotRun.** USD 100 and EUR 100 remain a basket. If and only if an approved quote is 1.20 USD/EUR at cutoff, the USD view is USD 220 with both underlying amounts preserved.

## R

**NotRun.** Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted.

## S

**NotRun.** Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work.

## T

**NotRun.** Read a stable two-page snapshot while new costs arrive. Existing totals stay unchanged for that snapshot, later rows appear in a newer view; incomplete reads cannot claim completeness.

## V

**NotRun.** Two migrated jobs show equal aggregate values but swapped source references. Cutover blocks; old readers remain usable and no effects are recreated.

## X

**NotRun.** Run the same exact input through the registered owner and domain adapter; compare numeric values, units, and undefined-result status. A float-only legacy result may be displayed as tagged legacy evidence but is not promoted.

## Y

**NotRun.** Run cold and warm passes with sparse and dense scopes, stable input, resource budgets, exact output count and cancellation; keep baseline measurements separate from acceptance.

## Z

**NotRun.** Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation.
