# Batch 224 — Currency and calendar symbol qualification

Pinned source: Benwellonedge28/Vimbai@20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Complete reads: currencies.rs (13388348dddf5744e8a45cab3c223aea784210bc), dates.rs (c6a2e8b74659c24ef1981631cfe21b09d854d615). This refines Batch 215, not a new architecture or contract. Accounting independent.

| Symbol | Observed behavior | Acceptance obligation |
|---|---|---|
| currency | trims, uppercases, rejects unknown | retain validated identity; bind historical edition separately |
| decimal_places | unknown defaults to 2 | strict path rejects unknown; legacy adapter only after validation |
| written | formats at minor units | presentation only; never replace exact stored Money |
| converted | positive rate, validates codes, same code returns unchanged, otherwise rounds target | preserve rate direction, provenance, exact intermediate and explicit rounding; qualify same-code policy |
| same | case-insensitive trimmed equality | not proof of valid identity |
| month_of | checks year/month only | distinguish period extraction from full date validation |
| day_of | month 1–12, day 1–31 | reject impossible dates and malformed shape; leap-year fixtures |
| days_between | subtracts parsed days | preserve signed difference; strict validated dates |
| date_of | unchecked shifted arithmetic | checked supported range and roundtrip |
| date_after | unchecked addition | reject overflow explicitly |
| instant_of | numeric f64 accepted including nonfinite; malformed clock defaults zero; offsets may default zero | strict finite timestamp, component and offset validation; distinguish missing and invalid |
| first_of_next_month | default year/month and 31-day fallback | explicit calendar policy; no silent fallback in strict path |
| month_before | default year/month | validate instant and calendar context |
| written_at | floors f64 then casts | validate range and finite input; preserve precision on authoritative path |

## Acceptance fixtures (proposed, not executed)
- Unknown XYZ cannot acquire precision on authoritative path; JPY/KWD/USD preserve reference minor units; same-currency amount retains original precision; nonpositive rate rejected.
- 2026-02-30 and 1900-02-29 rejected; 2000-02-29 accepted; date roundtrip within declared range; overflow rejected without panic.
- NaN, infinity, malformed clock, out-of-range seconds and malformed offset rejected; equivalent UTC offsets yield equal instants; legacy whole-second rendering remains explicitly lossy.
- Preserve existing valid-input behavior through G5 consumer migration; do not silently change legacy signatures before call-site qualification.

## Existing evidence routes
- `common/rust/crates/common/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md` SHA-256 `0bf26a7ffb3cc58eb6d4fd97b2094d30951c98f739dabec8e828299d4ac8bb45`
- `common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` SHA-256 `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9`
- `common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` SHA-256 `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`
- `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` SHA-256 `5b51609b6340af3704d2822cc9a1e253c61c9cf936db7ca045cb63397a5a2927`
- `common/rust/crates/common/assurance/TEMPORAL-HISTORICAL-QUALIFICATION.md` SHA-256 `dd4bceb00903f15435d98bc2742be105cbcdac3b5685c53a6b39c757b87aef95`

Nine of thirteen source files inspected in current tranches. ISO catalogue, FX, Money and lib remaining for tranche-level closure; catalogue completeness not established. No source changes, new dependency edges, test execution or gate closure.
