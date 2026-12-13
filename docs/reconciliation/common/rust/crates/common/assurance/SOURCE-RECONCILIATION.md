# Common source reconciliation — Batch 38

Status: proposed corrective contracts; static review only, not implementation approval. Source retrieved from main on 2026-12-10; blob identities below, not a pinned commit. Preserve all 487 proposed candidates and original requirements. Original specialist designs and caller inventory remain outstanding.

## Source evidence

- `rust/crates/common/src/money.rs` blob `b16044469561c837cd6dde8ab67bf3f6600dca05`.
- `rust/crates/common/src/fx.rs` blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`.
- `rust/crates/common/src/numbers.rs` blob `527a3822d8574b88cd0b90a815371336839bcd29`.

## Corrective contracts

| ID | Observed symbol and defect | Target responsibility and acceptance oracle |
|---|---|---|
| SRC-001 | Money::allocate rounds each share rather than flooring; negative residual is repeatedly decremented | Common exact allocation: allocate absolute integer minor units by exact quotient/remainder, distribute residual by stable tie key, restore sign; sum equals rounded target. For 0.02 across three equal weights at scale 2, return 0.01, 0.01, 0.00 and terminate. Negative mirror must conserve. |
| SRC-002 | split_evenly rounds base then only adds positive units | Same allocation primitive; 0.03 across two zero weights at scale 2 must conserve under explicitly selected equal-weight policy. Reject unsupported policies; never silently clamp. |
| SRC-003 | Money::from_json and amount_of use as_f64 and fallback zero; null/missing become zero | Wire adapter validates canonical decimal text; Common parses exact decimals. Distinguish absent, invalid, zero. Legacy conversion explicitly labelled; 9007199254740993 must survive or be rejected, never change silently. |
| SRC-004 | Money::over returns zero on zero denominator; Div bypasses guard | Common checked division with typed error and explicit precision/rounding context. Zero denominator must fail consistently; 1/3 requires explicit approximation policy. |
| SRC-005 | Money::over hardcodes scale 34; round clamps negative scale to zero | Common explicit numerical context; reject unsupported scale or define rounding to tens/hundreds. No hidden precision policy. |
| SRC-006 | numbers::money uses binary float and two decimal places; round_dp passes nonfinite values | Compatibility-only facade; authoritative monetary paths use Money and explicit denomination/rounding policy. Test 2.675 decimal half-even = 2.68, and reject nonfinite authoritative inputs. |
| SRC-007 | fx::gap hardcodes 5 percent and accepts negative rates | Common computes validated rate difference; application/domain supplies threshold policy. Reject nonpositive rates; test configurable thresholds and exact boundary equality. |
| SRC-008 | fx::dated validates only string shape; Rate::new accepts invalid dates | Common calendar owns validated dates; reject 2026-02-30 and invalid rate rows before selection. |
| SRC-009 | RateTable::in_force selects by date alone; same-day/source precedence implicit | Market data owns immutable observations, effective and knowledge times, provenance; explicit selection policy, deterministic tie resolution or ambiguity error. Permutation test with conflicting same-day quotes. |
| SRC-010 | Rates::for_item encodes accounting recognition/translation choices; Translated::balances subtracts its own computed residual | Accounting owns policy and independent reconciliation; Common owns pure arithmetic and typed rates. Test fair-value nonmonetary measurement and independently supplied translation adjustment; no tautological assurance. |

## Migration gates

1. Preserve legacy exports until every caller is inventoried and compatibility tests exist. Do not move modules or change source in this design batch.
2. Common owns pure exact arithmetic, currency and calendar semantics; accounting owns recognition and translation policy; application orchestrates; wire validates transport; ledger-core owns posting invariants; database owns durable atomic persistence.
3. Resource budgets must be explicit and configurable; allocation must terminate in work bounded by input size and arithmetic cost, not amount magnitude. Test negative amounts, zero weights, huge values and malformed input.
4. Pin repository commit, inspect all consumers and tests, recover original specialist designs, run independent executable oracles before D4 certification. Existing tests were read in retrieved files but not executed.

## Batch 39 — remaining module review (2026-12-10)

Repository: Benwellonedge28/Vimbai, main, individual Git blob IDs below; not a pinned commit. dates.rs and iso_currencies.rs were only partially displayed; findings limited to inspected portions. No tests executed.

### SRC-011 — `currencies.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/currencies.rs (blob `13388348dddf5744e8a45cab3c223aea784210bc`).

Observed: decimal_places defaults unknown codes to 2; converted rounds to target minor units.

Target contract: Currency: validated code and explicit conversion quantization policy; retain exact intermediate and separate wire scale from display scale.

Acceptance evidence required: Unknown XYZ rejected; JPY/KWD and six-place wire round-trip; same-currency identity.

### SRC-012 — `iso_currencies.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/iso_currencies.rs (blob `c16034b4a11abc8c199742f77ce7c98422919e23`).

Observed: Inspected declaration has static code/name/minor_units only; catalogue completeness not verified.

Target contract: Currency: immutable versioned reference snapshots with validity intervals, provenance and explicit unavailable minor units.

Acceptance evidence required: Historical redenomination, overlapping editions, missing minor units; independent catalogue comparison.

### SRC-013 — `dates.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/dates.rs (blob `c6a2e8b74659c24ef1981631cfe21b09d854d615`).

Observed: day_of permits February 30; date_after uses unchecked addition; instant_of accepts parsed nonfinite float.

Target contract: Calendar: validated civil dates, checked arithmetic, typed integer instants; explicit offset semantics.

Acceptance evidence required: Reject 2026-02-30, NaN and infinity; extreme offsets return typed error; leap-year roundtrip.

### SRC-014 — `clock.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/clock.rs (blob `7d656493ea94c194df5e14d12ef5bfac27a9383e`).

Observed: moment uses system time f64 and maps pre-epoch failure to zero.

Target contract: Runtime supplies explicit clock evidence; pure Common receives typed instant; monotonic elapsed time distinct from wall time.

Acceptance evidence required: Injected pre-epoch, rollback, equal timestamps and unavailable clock; replay independent of live time.

### SRC-015 — `document_money.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/document_money.rs (blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`).

Observed: exchange_rate treats unsupported JSON types as absent and accepts lossy float.

Target contract: Wire owns strict parsing; Common validates typed positive rate; distinguish absent, malformed and valid.

Acceptance evidence required: Boolean/object/empty string rejected under strict schema; exact decimal rate retained; absent explicitly handled.

### SRC-016 — `ledger.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/ledger.rs (blob `59a910da33250918945d6c4d50e9ce5c8f9facb4`).

Observed: replayed_balances substitutes zero for malformed amounts and empty party for missing ID; linear lookup per row.

Target contract: Ledger Core owns authoritative replay; subsidiary projection belongs to ledger services or domain, not Common; typed validated events, stable order and indexed accumulation.

Acceptance evidence required: Malformed event fails projection; missing party rejected; independent replay equality; high-cardinality scaling and deterministic ordering.

### SRC-017 — `hash.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/hash.rs (blob `d594ca880ce8314235789b428afc40426067b420`).

Observed: sha256_hex copies input; custom implementation; no streaming interface shown.

Target contract: Shared cryptographic provider owns reviewed streaming digest; ledger owns commitment framing; preserve digest compatibility.

Acceptance evidence required: Published vectors, chunk partition equivalence, large-stream bounded memory; verify historical commitments.

### SRC-018 — `ids.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/ids.rs (blob `15163aa4bfbf170f18c5845733a2be5b1c3f4512`).

Observed: service_id combines wall time and process-local counter; UUID shape is not random UUID guarantee.

Target contract: Platform/runtime supplies approved ID generation; pure calculation accepts ID; persistence enforces scoped uniqueness; idempotency key separate.

Acceptance evidence required: Concurrent processes, restart, offline merge, clock rollback, duplicate rejection; deterministic replay with supplied IDs.

### SRC-019 — `normal.rs`

Source: https://github.com/Benwellonedge28/Vimbai/blob/main/rust/crates/common/src/normal.rs (blob `659c69aa78b9b26481d995fbf38203db360ca914`).

Observed: d1_d2 divides by volatility and sqrt(years) without domain checks; CDF tail cancellation; fixed iteration cutoff.

Target contract: Statistics owns distributions; financial_math owns pricing; explicit model assumptions, domain errors, tolerance and resource budget; wire owns payload_text.

Acceptance evidence required: Zero expiry intrinsic value, zero volatility limit, negative inputs rejected, tail oracle, put-call parity and tolerance failure.

