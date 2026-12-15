# Migration gates 120

- outstanding_after: preserve overpayment separately; fixture principal 100, settled 120: outstanding zero, excess 20, never discard excess.
- by_currency: preserve separate denominations; 100 USD and 100 EUR are not a 200-unit total.
- settled_for: require document identity, counterparty, direction, currency and committed settlement evidence; identical references on opposite sides must not cross-match.
- fx_balances: bind snapshot and rate provenance; missing rate is incomplete, not zero or parity.
- write_off: require recognised exposure and authorised treatment; repeated operation returns original outcome, not another write-off.
- list_written_off: snapshot-bound pagination, preserve correction history.
- provide: target allowance 80, existing 100 yields release 20; zero target is valid with evidence; distinguish missing estimate from zero.
- list_provisions: retain effective and recording dates and original evidence.
- tax_ledger: opening 100 plus obligation 50 less settlement 30 yields 120 on the same scope and snapshot.
- settle_tax: consume authoritative settlement observation; no money transfer; uncertain commit resolved by original operation identity.

All monetary operations delegate canonical numerical primitives; Taxation owns statutory obligations; Accounting owns recognition and treatment; Ledger Core validates; adapters commit; Ledger Services supplies authoritative retrieval and evidence. No new upstream implementations. These gates are proposed, not executed tests. Caller discovery remains open.
