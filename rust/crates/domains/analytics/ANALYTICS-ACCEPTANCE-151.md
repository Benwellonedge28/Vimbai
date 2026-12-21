# Ownership

This file owns acceptance for 1,521 added Analytics Rust companions against `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. It reconciles planned analytics with existing benchmarking and upstream owned results.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

The existing [benchmarking module](src/benchmarking.rs) limits initial retrieval to 500 rows and exposes historical scores as percentiles, including values above 100. Keep that wire behavior for the explicitly legacy route. For qualified results distinguish performance index from percentile and prove comparability. The [Data warehouse](../data/src/warehouse.rs) can describe a query while returning empty results without calculating them; never reuse that response as a verified zero or complete empty dataset. Existing [Ledger Core analytics](../../kernel/ledger-core/src/analytics.rs) carries documented legacy approximations; new reports must consume qualified ledger/accounting evidence.

The planned `benchmarking module root` (planned; not in the current draft) overlaps the flat existing root. Introduce new child interfaces beneath the flat root, preserving exports; activate the directory root only by an atomic migration that removes the old root in the same change.

# Integration

```text
pinned owner fixtures and qualified analytical methods
   ↓
Analytics readiness and compatibility gates
   ↓
verified analytical dataset and reporting consumers
```

Implement metric/data qualification first; then typed query and exact reductions, benchmarks, versioned models and scoped publication; cut over only after compatibility and recovery evidence.

# Scalability

No semantic limit is imposed on eligible datasets. Require complete results past a 500-record boundary and record explicit resource continuation instead of silent truncation.

# Determinism

Pin scope, dataset, source revisions, exact method and cutoffs. Snapshot replay must retain same values, limitations and comparability.

# Resource safety

Use safe Rust and owned isolated fixtures. Do not execute production actions from a derived insight or send actual financial, employment or operational recommendations from fixtures.

# Errors

Record Pass, Fail, Blocked and NotRun independently. Existing tests do not qualify these proposed case results or D4.

# Serialization

Version fixture source, exact numbers and units, deadline and policy editions, result completeness and evidence status. Preservation of qualification metadata is mandatory.

# Testing

## Handoff qualification

Qualify measured coverage as ten of twelve underlying observations, not the average of group percentages. A computed zero is verified only when all required observations qualify; incomplete coverage is distinct from zero. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A

**NotRun.** Two groups have 1/2 and 9/10 coverage. Qualified overall coverage is 10/12, not 70%. A zero denominator is undefined; unknown is distinct from zero.

## B

**NotRun.** For a query of ten required inputs, nine available does not qualify a complete total. After all ten become available, ten observed zeroes publish VerifiedZero, not NotRun or Empty.

## C

**NotRun.** A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid.

## D

**NotRun.** USD 150,000 versus verified comparable median USD 100,000 yields index 150 and 50% above median; with no distribution, percentile is Unavailable, not 150. A lower-is-better metric reverses the comparative direction only.

## E

**NotRun.** A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause.

## F

**NotRun.** A prediction for June based on a May 31 cutoff cannot use a June observation. Lower and upper bounds remain separate from point estimate; an unavailable interval is not zero uncertainty.

## G

**NotRun.** A cost-reduction recommendation has a projected USD 20 benefit and USD 5 estimated cost; only show assumptions and options. It cannot post, send, approve or move funds.

## H

**NotRun.** USD 100 posted and USD 40 awaiting receipt yields USD 100 qualified actual plus a separately labelled pending USD 40; role denial returns no protected figures.

## J

**NotRun.** A USD 100 invoice with verified but unapplied USD 30 collection remains USD 100 outstanding. Once application is qualified, report USD 70 outstanding at the new cutoff; do not double subtract on replay.

## K

**NotRun.** Ten dispatched units include seven accepted. Inventory analytics records 7 qualified accepted and 3 pending, not 10 accepted; no stock or journal is written.

## L

**NotRun.** Two time periods use different eligible cohorts; do not publish a growth comparison until comparable cohorts are defined. A missing meter reading is unresolved even when other sites report zero.

## M

**NotRun.** A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return.

## N

**NotRun.** A previously entitled reader loses access after a cached result was prepared. A reload and export return neutral denial; neither row existence nor counts leak.

## P

**NotRun.** Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged.

## Q

**NotRun.** USD 100 plus EUR 100 stays a currency basket. Qualified rate 1.20 USD per EUR produces a USD 220 view, with original amounts preserved. The next day’s quote cannot rewrite that snapshot.

## R

**NotRun.** Render a partial aggregate and retain its visible limitation. A later approved export is recorded separately; no receiver acceptance can be inferred from creation or dispatch.

## S

**NotRun.** Preserve the old 150-style benchmark number for replay, but map it to a performance index only when basis evidence supports that interpretation. Mismatched source links block migration even with equal totals.

## T

**NotRun.** Reject dependency cycle A→B→A before evaluation. A valid plan cannot add an amount to a duration or silently publish a float as an exact amount.

## W

**NotRun.** Run cold and warm 501-row authorized fixtures and verify identical exact results with recorded resource use; a cancelled evaluation reports incomplete readiness.
