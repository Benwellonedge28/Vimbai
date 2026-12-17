# Lease measurement and schedule

Pinned source: [rust/crates/calculations/ifrs/src/lease_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lease_accounting.rs). Git blob `2b66abec32d10f3036e60d81973ece304bf11d5c`.

**Observed at the pin.** calculate_ifrs16 discounts payments/residual and derives ROU after direct costs and incentives; measure_lease_liability rolls interest and principal.

**Implementation and preservation contract.** Preserve period convention, renewal and exemption branches; measurement is not owning, posting or settlement.

**Acceptance and floor.** Two payments100, zero rate/residual gives liability200; costs20 less incentive5 gives ROU215; principal100 each, interest0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
