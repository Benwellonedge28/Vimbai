# Foundational integrity qualification — Batch 53

Status: proposed design, not implemented. Evidence from Batch 53 repository inspection at commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Preserve original OVL/CO/DA/FC registers; exact finding mapping remains pending.

## Evidence

| Source under common/src | Git blob | Observation |
|---|---|---|
| hash.rs | d594ca880ce8314235789b428afc40426067b420 | SHA-256 copies entire input and pads it; published vectors present |
| ids.rs | 15163aa4bfbf170f18c5845733a2be5b1c3f4512 | wall clock XOR process-local atomic sequence; UUID-shaped markers |
| clock.rs | 7d656493ea94c194df5e14d12ef5bfac27a9383e | f64 epoch seconds, zero fallback on pre-epoch error |
| dates.rs | c6a2e8b74659c24ef1981631cfe21b09d854d615 | day_of checks month 1–12 and day 1–31 only; instant_of accepts parsed f64 |
| currencies.rs | 13388348dddf5744e8a45cab3c223aea784210bc | decimal_places defaults to 2; converted validates codes and positive rate |
| iso_currencies.rs | c16034b4a11abc8c199742f77ce7c98422919e23 | static ISO catalogue; opening inspected, completeness unverified |

## FI-01 — Digest compatibility
Common owns reusable byte digest interfaces, not ledger commitment semantics. Provide incremental update/finalize with checked length and bounded buffering; use an independently qualified implementation. Preserve SHA-256 output for identical historical bytes; canonical encoding version is explicit and separate from digest algorithm. Reject unsupported versions. Acceptance: independent published vectors, empty input, padding boundaries 55/56/63/64/65 bytes, arbitrary chunk partitions, resource cancellation and historical ledger golden vectors. No Ledger Core changes in this batch.

## FI-02 — Identifier uniqueness
Separate opaque service identifiers, deterministic content identities and idempotency keys. Do not treat the existing clock/counter format as random UUIDv4 or authentication evidence. New random identifiers require qualified entropy supplied through an explicit interface; failure must not silently fall back to clock values. Persistent uniqueness enforcement belongs to the owning storage boundary. Preserve existing identifiers and wire compatibility. Acceptance: concurrent generation, independent processes, restart, clock rollback, entropy failure, duplicate insertion and replay of supplied IDs. Statistical tests alone cannot prove uniqueness.

## FI-03 — Clock contract
Distinguish wall-clock observation, monotonic elapsed duration and caller-supplied effective time. Inject clock capability at orchestration boundaries; pure calculations receive explicit time. Represent authoritative instants with checked integer seconds and fractional units, with documented epoch and range. Report unavailable clock explicitly; epoch zero remains a valid instant. Acceptance: pre-epoch, clock rollback, precision round trip, unavailable clock and replay without reading host time.

## FI-04 — Calendar validation
Calendar owns civil date validation and conversions. Validate month-specific day counts, leap years, offset ranges and finite numeric timestamps. Distinguish civil date from instant; never silently reinterpret an unspecified zone as UTC unless a versioned policy explicitly defines it. Checked arithmetic for extreme offsets. Acceptance: reject 2026-02-29 and 2026-04-31; accept 2024-02-29; reject NaN/infinity; test offset crossings and overflow. Preserve legacy parsing only behind explicit compatibility policy.

## FI-05 — Currency history
Currency owns stable denomination identity and dated reference revisions. Record source, effective interval, revision, minor units and supersession; distinguish code reuse from denomination identity. Offline snapshots are immutable and independently verifiable; unavailable historical data yields explicit failure. Acceptance: redenomination, overlapping revisions, missing source, historical replay after catalogue update and unknown code. Do not claim current catalogue completeness without authoritative comparison.

## FI-06 — Precision and conversion
Money owns exact decimal arithmetic; Currency owns denomination metadata; FX owns rate semantics. Validate code before selecting precision. Unknown precision is not two decimals by default at authoritative boundaries. Distinguish display scale, settlement scale and six-decimal journal wire policy. Explicit rate direction, source and rounding policy; preserve exact same-denomination amounts. Acceptance: zero/negative rates, unknown code, 0/2/3 minor units, signed ties, large values, same-currency precision and historical rate replay.

## FI-07 — Replay
Replay consumes immutable input, policy and reference revisions, algorithm version and explicit time. No implicit clock, locale, latest catalogue or random identifier generation in replay. Preserve historical bytes and hashes. Acceptance: same fixtures across architectures and offline/online environments; compare canonical outputs and typed failures. Historical migration must be additive, never rewrite committed records.

## FI-08 — Qualification and resources
Declare configurable resource budgets; checked length, arithmetic and allocation; no arbitrary business limits. Separate digest integrity from authenticity and authorization. Require independent test vectors, consumer call-site inventory, resolved dependency graph, failure injection and reproducible build evidence. Roll back migration on historical digest mismatch, identity collision, unexplained financial differences or wire incompatibility. No D4 promotion until executable evidence is accepted.

## Migration sequence
Inventory consumers; freeze historical fixtures; introduce typed interfaces alongside legacy APIs; qualify adapters; migrate callers individually; verify cross-platform and historical compatibility; retire legacy paths only after evidence review. No source modification authorized by this design.


## Batch 103 — Identity and evidence
29 existing file contracts received targeted dispositions in `assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md`. No new FC identifiers or admitted edges; 187 incomplete contracts retain status. Reference streaming comparisons passed 36/36; Rust qualification pending.
