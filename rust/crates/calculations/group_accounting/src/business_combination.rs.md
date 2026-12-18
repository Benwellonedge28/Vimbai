# JSON purchase-price allocation

Pinned source: [rust/crates/calculations/group_accounting/src/business_combination.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/business_combination.rs). Git blob `3aa912560b16a08a4c0e9a43e15f846f49c08ab7`.

**Observed at the pin.** acquire uses tangible/intangible assets, absolute liabilities and consideration/NCI, reports acquisition cost separately and floors divisor at1.

**Implementation and preservation contract.** Keep old raw goodwill and optional suppression, no verified accounting or compliance.

**Acceptance and floor.** Liability +20 versus −20 same net assets; zero assets finite, acquisition cost changes separate field.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
