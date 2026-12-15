# Common Design Authority

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Design-only upstream review; no Common or Calculations Rust files read. No upstream changes authorized.

Common master establishes reusable deterministic portable primitives and excludes accounting, ledger and calculations authority. Consume planned canonical Money, calendar, currency, classification, contracts, economic events, units, valuation and financial mathematics contracts; exact signatures pending specialist review. Accounting owns policy selection, recognition, classification decisions and posting intent, not primitive definitions. Missing APIs are blockers. Test exact amounts, invalid dates, currency mismatch and historical version replay; do not add fallback implementations.
