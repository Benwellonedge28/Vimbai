# Document totals and formatting

Pinned source: [rust/crates/calculations/reporting/src/documents.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/documents.rs). Git blob `1a19d03fa390860bda89553f746a5072b5e8e886`.

**Observed at the pin.** generate and generate_batch round displayed lines but compute subtotal/tax/grand totals from unrounded figures; missing quantity one and price or rate zero; caller supplies ID.

**Implementation and preservation contract.** Preserve rounding order and missing-field behavior on legacy API. Draft is not issued invoice, tax determination, or official receipt.

**Acceptance and floor.** Many fractional lines detect sum-of-rounded versus rounded-sum; missing quantity and absent ID not fabricated.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Preserve document calculation versus issued artifact boundary

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1a19d03fa390860bda89553f746a5072b5e8e886`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns preview arithmetic; Documents owns immutable byte artifact and role-scoped receipt.

**Typed input and preconditions:** BookScope, ordered unique typed line inputs, exact quantity/price, tax evidence revision, TemplateRevision and renderer policy.

**Required result:** Return an explicitly versioned calculation with exact line totals, declared rounding boundary and digest dependency. Only Documents issues artifact receipt after readback.

**Failure/no-effect boundary:** A preview with missing quantity or price cannot qualify an issued document by legacy default. No ledger write or filing.

**Acceptance cases (NotRun):**

- B104-07-A: Absent quantity is MissingQuantity, whereas an expressly authorized quantity zero remains zero.
- B104-07-B: Calculated amount unchanged but template revision changed: require a new render and never reuse previous byte receipt.
