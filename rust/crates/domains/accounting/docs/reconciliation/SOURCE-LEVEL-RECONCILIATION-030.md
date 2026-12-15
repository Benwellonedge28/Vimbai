# Source reconciliation 030
Baseline commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. First 5000 characters each; remaining bodies and callers unverified.

## document_currency.rs — 4a0b0007dbbc04595fa753aba4e47c830df93bc1
Preserve original document currency, rate, total, discount and tax. Existing conversion uses round(2); same-currency branch ignores failed rate parsing and accepts zero. Require validated currency pair, effective rate evidence, functional currency distinct from presentation currency, declared precision and allocation conservation. Missing currency may use an explicitly authorised book default only. Delegate conversion to Common declared contracts; unresolved API is a blocker.

## exchange.rs — e42bd492c01c6bf26602139aa5dbd83784e7f7ba
Preserve posted-only gains/losses, reversals and account detail. Name substring matching and ExchangeSettlement source label are not authoritative classifications. Replace with versioned account purposes and settlement/revaluation evidence; support framework-specific presentation including OCI where applicable. Replace 4000-entry scan with complete ledger-service snapshot queries. Do not infer spendable cash from realised gain.

## cash_flow.rs — b5dc9f0871c5f64dc31e134ab3bf1403dcb8df5f
Preserve immutable statement versions and operating/investing/financing totals. Numeric JSON passes through f64 with zero fallback; missing direction defaults inflow. Require exact wire decoding, explicit direction and validated classification, authoritative opening/closing cash and reconciliation including FX effects where applicable. Separate user-authored drafts from verified actual statements. No independent balance engine.

## cash_flow_schedule.rs — a72949d9a81225838ed6cc4fc8b383d80999034c
Preserve saved schedules and historical legacy outputs. build_entries iterates inflows only, unlike pair; initial investment excluded; malformed elements become zero. Version corrected schedules with union of dated intervals, explicit initial outflow once, exact amounts and explicit missing-data semantics. Separate actual project accounting from forecasts owned by Finance/Budgeting; generic arithmetic delegates Common. Preserve legacy missing-record response only in compatibility adapter. No upstream Rust inspected or changed.
