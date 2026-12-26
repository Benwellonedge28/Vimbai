# Static currency service compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A conversion less a spread of 0.2%, at the rate the caller sends. The conversion is in exact decimals and answered as text.

| Rule | Where it is tested |
| --- | --- |
| Without `exchange_rate` the request is refused. Until 2026-12-26 a table of four fixed rates was used, and 1 for any other pair | `a_conversion_takes_the_spread_off_the_rate_that_was_sent` |

Still open: the transaction and the hedge in this file work in floats and answer with fixed figures. See the readiness register.

Pinned source: [rust/crates/calculations/treasury_fx/src/multi_currency.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/multi_currency.rs). Git blob `ef913957c45776be895e5c7d6c98971601de6d53`.

**Observed at the pin.** convert_fixed uses direct/reciprocal fixed table; process_transaction assumes USD functional behavior and models nonUSD fee; create_hedge uses placeholders.

**Implementation and preservation contract.** Preserve legacy inputs and fields with fixed-table and model labels, no exchange or hedge execution.

**Acceptance and floor.** Known direct and inverse requests, unsupported pair, USD vs nonUSD transaction path.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Multi currency legacy behavior and qualified evidence

### Ownership

This file owns the multi currency interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/multi_currency.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. convert_fixed uses direct/reciprocal fixed table; process_transaction assumes USD functional behavior and models nonUSD fee; create_hedge uses placeholders. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Multi currency legacy behavior and qualified evidence
   ↓
Multi currency result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Known direct and inverse requests, unsupported pair, USD vs nonUSD transaction path. Verify legacy compatibility separately and do not report an effect absent owner evidence.
