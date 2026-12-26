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

---

## Reconciled contract: Currency authority — currencies.rs

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Currency authority — currencies.rs

Status: D2 candidate; unclaimed local design; proposed interfaces, not implemented.
Source: rust/crates/common/src/currencies.rs
Commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6
Blob: 13388348dddf5744e8a45cab3c223aea784210bc
Inspection: complete source.

### Source assessment
`currency` normalizes and returns a static IsoCurrency; `decimal_places` defaults unknown codes to 2; `written` rounds; `converted` validates both codes and positive rate, returns unchanged amount for same code; `same` compares text without validation. Existing tests cover JPY, KWD, USD, ZWG, unknown codes and same-unit precision.
### Proposed contract
Common owns monetary-unit identity and quantization, not exchange-rate sourcing or Book authorization. Introduce opaque UnitId(namespace, stable_id), UnitRevision(id, revision, effective interval, display code, settlement quantum, accounting quantum, provenance), RegistrySnapshot and ValidatedUnit. Resolve(code, namespace, effective_at, snapshot) -> Result<ValidatedUnit, CurrencyError>; ambiguous aliases, unknown units and unavailable historical revisions are distinct errors. ISO data is a versioned seed, not a ceiling. Local units require explicit namespace and authorized registration; never imply legal tender status. No network needed for a pinned snapshot. Separate display formatting from posting quantization. Use Money checked arithmetic from money.rs.md; currency code alone is not an amount type. Conversion accepts a validated source/target pair and a direction-bound rate receipt; same-unit identity conversion requires no rate or exactly one, never silently ignore a contradictory rate. Return exact intermediate, quantized result, rounding residual and policy revision. Do not infer jurisdiction or currency from locale.
### Integration and migration
Review iso_currencies.rs, fx.rs, document_money.rs, ledger.rs, Book settings and wire consumers before freezing signatures. Legacy codes resolve against a recorded historical catalogue; ambiguous codes quarantine for operator review. Preserve original amount and unit metadata; never retroactively revalue posted entries. Replace fallback callers with explicit errors; display-only placeholders must not enter posting. Registry updates use authenticated provenance and atomic revision publication; existing readers pin snapshots. Tenant-defined units cannot override another namespace. Bound parsing, registry size and arithmetic by deployment budgets; reject exhaustion without partial update. No secrets or raw financial values in public errors. Safe Rust only in first-party code.
### Acceptance criteria
1. Unknown code cannot produce a posting quantum.
2. JPY and KWD seed examples resolve correctly.
3. Historical revisions remain resolvable after update.
4. Same alias in two namespaces cannot resolve ambiguously.
5. Same-unit contradictory rate is refused.
6. Conversion records exact residual and policy revision.
7. Offline pinned registry produces identical results.
8. Unauthorized registry modification fails without change.
9. Concurrent update cannot mix revisions in one posting.
10. Resource exhaustion returns typed error without mutation.

### Freeze gate
Resolve nested instructions, actual consumers, shared contracts and acceptance evidence before D4; explicit digest approval before D5. No runtime verification claimed.
