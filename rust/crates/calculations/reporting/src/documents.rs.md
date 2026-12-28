# Document totals and formatting

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The totals of an invoice, a quote, a receipt or a statement. Addresses `business-documents-generate` and `business-documents-generate-batch`.

| Rule | Where it is tested |
| --- | --- |
| Tax is charged for each line, and the totals are rounded once at the end | `tax_is_charged_for_each_line_and_added_up_before_rounding` |
| A missing quantity is one, and a missing price is nothing | `a_missing_quantity_is_one_and_a_missing_price_is_nothing` |
| A price that cannot be read is refused. It was billed at nothing before | `a_price_that_cannot_be_read_is_refused_and_a_large_one_is_whole` |
| A document has the id it was sent with, or none | `a_document_has_the_id_it_was_sent_with` |
| A batch is of one company | `a_batch_stamps_every_document_with_its_company` |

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


## Documents compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of documents. The pinned source anchor is `rust/crates/calculations/reporting/src/documents.rs`, line 15. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate and generate_batch round displayed lines but compute subtotal/tax/grand totals from unrounded figures; missing quantity one and price or rate zero; caller supplies ID. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Documents compatibility and qualified results
   ↓
Scoped documents compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Many fractional lines detect sum-of-rounded versus rounded-sum; missing quantity and absent ID not fabricated. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
