# Compatibility conversion book

Pinned source: [rust/crates/calculations/treasury_fx/src/fx_rates.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/fx_rates.rs). Git blob `0b9923cfd69b2958b0b971ae09b5b03ea7497ee7`.

**Observed at the pin.** get_rate chooses direct then inverse then USD cross; convert applies target half-up compatibility; triangulate compares direct and rounded two legs.

**Implementation and preservation contract.** Keep historical rate-selection/metadata and rounding details, not live quote or exact protected Ledger Money authority.

**Acceptance and floor.** Direct/inverse/cross and no-pair fixtures, target scale and two-leg rounding difference.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Disclosed rate selection and rounding

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0b9923cfd69b2958b0b971ae09b5b03ea7497ee7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Treasury FX supplies pure calculation; configured quote authority supplies authenticated input.

**Typed input and preconditions:** ExactSourceAmount, DirectedPair, QuoteRevision, CurrencyCatalogRevision, Scale, RoundingMode and MethodVersion.

**Required result:** For qualified conversion multiply exact decimal/rational operands and round once to target scale; label the actual rule executed, not a forwarded parameter. Keep pinned RateBook float output as marked legacy.

**Failure/no-effect boundary:** No positive result on invalid or nonfinite quote; unsupported rounding selection is explicit failure. A conversion preview does not authorize posting.

**Acceptance cases (NotRun):**

- B103-08-A: Exact 1 × 1.005 at scale 2 returns 1.00 HalfEven and 1.01 HalfAwayFromZero under respective qualified methods.
- B103-08-B: Legacy choice field with a half-even label but half-up execution cannot be certified under HalfEven.


## Fx rates compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of fx rates. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/fx_rates.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. get_rate chooses direct then inverse then USD cross; convert applies target half-up compatibility; triangulate compares direct and rounded two legs. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Fx rates compatibility and qualified results
   ↓
Scoped fx rates compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Direct/inverse/cross and no-pair fixtures, target scale and two-leg rounding difference. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
