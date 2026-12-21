# Currency catalogue and exact conversion

Pinned source: [rust/crates/common/src/currencies.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/currencies.rs). Git blob `13388348dddf5744e8a45cab3c223aea784210bc`.

**Observed at the pin.** currency validates known codes; written and decimal_places choose presentation scale; converted uses exact Common Money with target rounding and explicit rate; same compares normalized code.

**Implementation and preservation contract.** Preserve legacy normalization and scale behavior by function; distinguish validation from fallback formatting and quote evidence.

**Acceptance and floor.** Use USD to JPY target zero decimals and KWD three, unsupported code validation, same currency and quoted-rate directions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Validate before using currency scale

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `13388348dddf5744e8a45cab3c223aea784210bc`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns accepted code and minor units; Book policy owns enabled currencies.

**Typed input and preconditions:** CurrencyCode, CatalogRevision, SourceMoney, TargetCurrency and explicit rate evidence when required.

**Required result:** Normalize and validate code first, then compare it to the approved Book currency set. For different currencies use target scale with the declared HalfEven policy. Same currency is an identity comparison, not a way to admit excess precision.

**Failure/no-effect boundary:** Do not use decimal_places fallback or formatting as currency admission. Reject unsupported, non-enabled or scale-incompatible values before any protected handoff.

**Acceptance cases (NotRun):**

- B103-02-A: Pinned JPY target scale 0 rounds exact conversion 2.5 to 2 and 3.5 to 4.
- B103-02-B: Unknown ZZZ is rejected before display-scale default can take effect; no qualified result.


## Currency edition and quantization boundaries

### Ownership

This file owns currency-code validation and explicit rounding/identity semantics.

### Does not own

This file does not own market-rate authority, payable recognition or policy selection.

### Invariants

Legacy decimal_places uses two when unknown and converted rounds on change of currency. Qualified code first resolves an admitted code and table edition; minor unit display never implies only that representation may be stored. Apply quantization only under declared caller policy and retain residual separately; same currency is identity, not a reason to quantize.

### Integration

~~~text
Qualified currency pair and explicit output basis
   ↓
Currency edition and quantization boundaries
   ↓
Money formatting and calculations consumers
~~~

### Scalability

Resolve table entries without accepting arbitrary display labels as identities; allow arbitrary exact value within configured numeric budget.

### Determinism

Pin code/table edition, source and target and rounding rule; exact same-currency amount remains unchanged.

### Resource safety

Use checked validation for unknown codes and no implicit conversion through float.

### Errors

CurrencyUnknown, RoundingPolicyMissing, RateDirectionMismatch.

### Serialization

Currency codes and table version, exact input and output amounts and declared residual units.

### Testing

**Proposed; NotRun.** Unknown code cannot inherit two decimals in qualified path. Same-currency 1.005 is unchanged until an explicit display rounding request.
