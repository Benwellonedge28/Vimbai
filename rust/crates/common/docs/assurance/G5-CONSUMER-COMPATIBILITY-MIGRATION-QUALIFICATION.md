# Batch 175 — G5 consumer compatibility and migration qualification

Status: proposed migration contract; G5 open. Fresh complete `rust/crates/common/src/lib.rs` at commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `73ad8040a697df04af553b24bb660f5b624d1a4a`. Twelve public modules: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers. Three reexported symbols: service_id, Money, MoneyError. Seven root functions. This is not a current HEAD or consumer call-site inventory.

## Root compatibility decisions
| Symbol | Existing behaviour | Proposed migration and acceptance |
|---|---|---|
| Money, MoneyError | Reexport from money | Preserve type identity; compile existing assignments; strict checked APIs additive |
| service_id | Reexport from ids | Preserve historical identifiers; qualify new generation separately |
| py_round | Float formatting then parsing, fallback original | Keep legacy output; migrate exact financial calculations to checked decimal; compare 2.675 and nonfinite inputs |
| py_round2 | Fixed two places | Keep legacy wrapper; strict caller chooses currency/report scale |
| py_float_repr | Display with suffix heuristic | Preserve legacy presentation; do not use as canonical financial encoding |
| favorable_adverse | Positive favorable, otherwise adverse | Preserve old classification including zero; domain owns variance sign policy |
| with_id | Inserts or overwrites object id; nonobject unchanged | Legacy wrapper only; strict boundary rejects conflicting identity and invalid shape |
| secret_from_environment | Reads process environment | Security/deployment owns resolution; migrate callers before retirement; never log secret |
| secret_from | VIMBAI_JWT_SECRET then JWT_SECRET, trims, skips blank | Preserve qualified legacy precedence during transition; no Common reverse import; test absent, blank and conflicting configuration with synthetic values |

## Nine inherited cohorts (not exhaustive)
| Cohort | Evidence inherited from Batch 119 | Required cutover comparison |
|---|---|---|
| Ledger Core | Manifest | Historical hash fixtures and Money identity; lib/cdylib build |
| Ledger Services | Manifest | Atomic rejection, duplicate submission and book isolation |
| Accounting | Manifest and standards excerpt | Journal proposals and arbitrary-window reports |
| Treasury FX | Manifest and exports | Rate direction, Money type and option tails |
| Wire | Manifest | Exact lexical decoding, schema edition and null/missing distinctions |
| Invoicing | Module documentation only | Locate callers; invoice and posting agreement |
| Taxation | Historical rates source | Jurisdiction edition, gross/net conservation and explicit unknown rate |
| Inventory | Historical design excerpt | Locate callers; quantity and cost conservation |
| Analytics | Historical design excerpt | Locate callers; historical metric and classification edition |

## Cutover state machine
Inventory -> baseline fixtures -> additive checked interface -> read-only shadow -> classify differences -> approved cohort switch -> observation -> retirement review. Each transition requires revision, target, resolved features, fixture digest, expected result, actual result and reviewer. Unknown consumers block retirement. Unexplained differences block switch. Intentional corrections require explicit approval and new semantic edition; never silently reinterpret historical data. Shadow calls cannot post or mutate authoritative state. Runtime and authoritative services own durable migration checkpoints, atomicity and idempotency; Common supplies pure conversion and validation only. Rollback changes routing or compatible code, never erases committed financial facts. If old readers cannot read newly committed editions, block rollback until a compatible recovery route is demonstrated. Offline clients retain edition-aware readers; unsupported versions fail explicitly, not by coercion. No fixed retirement date without consumer evidence.

## Gate evidence
All nine cohorts remain unqualified; no fresh call-site scan, Cargo build, Rust test, shadow run or migration execution. No new dependency edges or canonical paths admitted. Preserve all 312 prerequisite assessments as open. G5 and all other readiness gates remain open. Ledger Core design files unchanged. Python used only for archive processing and checksum verification.


## Batch 201 — Ledger Core consumer source qualification

Four pinned module files inspected; observed Common interfaces and proposed regression requirements are recorded in `assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md`. Preserve Money identity, legacy rounding/date/identifier compatibility and kernel hash-chain ownership. No source changes, executed Rust evidence or gate closure.


## Batch 202 - Ledger Services source qualification

Five declared modules retrieved at pinned commit. Money references in three modules; generic SHA-256 in integrity. Control account variance fallback at line 226 requires strict error qualification. See assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md. No gate closed.


## Batch 203 — Accounting source qualification I

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`. Receivables lines 340–341 convert parse errors to zero during sorting; qualify payable fallbacks separately. Preserve Money, date and currency interfaces. Bad-debt import scope remains unverified. Cumulative source files retrieved since Batch 200: 20. All gates remain open; no source changes or Rust execution.


## Batch 204 — Accounting source qualification II

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`. Cash flow lines 22 and 151 convert JSON through f64; departments line 273 defaults invalid percentages to zero. Qualify schedule padding separately. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 28. All gates remain open; no source changes or Rust execution.


## Batch 205 — Accounting source qualification III

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`. FX balances lines 328 and 331 substitute zero on read errors; FX revaluation line 42 delegates difference to Common. Expenses and Find reference scopes remain unverified. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 36. All gates remain open; no source changes or Rust execution.


## Batch 206 — Accounting source qualification IV

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`. Measures lines 344 and 350 substitute zero on parse errors; periods line 22 publicly re-exports month_of. Preserve Money and date interfaces. Cumulative source files retrieved since Batch 200: 44; Accounting modules 32/43. All gates remain open; no source changes or Rust execution.
