# Ownership

This file owns acceptance criteria for 403 planned Departmental module companions. Pinned baseline: `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. The proposed cases below are NotRun.

# Does not own

This file does not own executable code, authority approval, production readiness certification or changes to legacy APIs.

# Invariants

The pinned repository contains the Departmental master design but no implemented Departmental crate. Legacy Accounting [departments.rs](../accounting/src/departments.rs) preserves equal-share headcount compatibility, does not consult the cost pool’s included departments, and returns an implied billing journal rather than proving posting. Costing [job_costing.rs](../costing/src/job_costing.rs) records a cost entry before updating the aggregate; a line acknowledgment alone does not prove the aggregate was refreshed. Use retained baseline behavior as a compatibility check; new qualified reads and commands require independent receipts.

# Integration

```text
Repository-pinned Departmental and owner fixtures
   ↓
Departmental acceptance boundary
   ↓
crate implementation and regression tests
```

# Scalability

No semantic limit is imposed on scoped requests, quantities or departments. Exercise parallel writes across independent scopes and bounded reads from a stable revocable snapshot.

# Determinism

Use fixed authorization, scope, exact quantities, calendars, clocks and source IDs; replay cases with shuffled ingestion where semantically equivalent.

# Resource safety

Inject lost replies and unavailable owners in isolated test stores. Keep fixture receipts separate from real evidence and never transmit funds.

# Errors

Record Pass, Fail, Blocked or NotRun separately; documentation validation is not runtime acceptance.

# Serialization

Cases use integer or exact decimal quantities with explicit unit and currency, versioned identity references and typed status. Missing, zero and outcome unknown never serialize as synonyms.

# Testing

## Handoff qualification

Assignments of 0.6 and 0.5 cannot both fit a validated 1.0; missing availability stays unknown.

Pinned owner: `rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D135-A

**Planning, committee and workforce (NotRun).** Two departmental assignments for HR person P overlap 10:00–12:00; a 1.0 verified available unit cannot cover shares 0.6 and 0.5. At the former manager term end, a successor proposal without active appointment cannot approve. With 18 approved hours and a documented 36-hour schedule, qualified FTE is 0.5; withholding the schedule yields EvidenceMissing, not 1.0. Re-run at pinned revisions without altering earlier reports. Proposed test: active approved plan cannot be activated with a now-invalid dependency.

## D135-B

**Resource conservation and destination receipts (NotRun).** A department requests ten stock units. Inventory confirms seven dispatched and six accepted by destination; visible states are seven dispatched, six accepted, one unresolved in transit, three not dispatched. A simultaneous attempt to exclusively reassign the in-transit resources must not commit. Asset and Facilities assignments never create ledger, disposal or maintenance clearance. On timeout, reconcile using the original request before retry.

## D135-C

**Service contract, request and fulfillment (NotRun).** Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes.

## D135-D

**Charging, costing and finance (NotRun).** At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete.

## D135-E

**Financial attribution and shared performance (NotRun).** Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states.

## D135-F

**Scenario and benchmark reproducibility (NotRun).** For planned scenarios with 6 accepted service units and USD15.00 eligible exact costs, qualified unit cost is USD2.50; zero units yields an undefined unit cost. A comparison with different output coverage remains incomparable unless an approved normalization is applied. Replaying frozen inputs reproduces results regardless of arrival order. Scenario approval alone cannot enact closure or outsourcing.

## D135-G

**Durable recovery and migration (NotRun).** Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot.
