# Symbol-specific authority gates

- delete_entry: committed entry deletion forbidden; draft deletion requires trusted scope and revision.
- delete_account: preserve historical references; retirement rather than destructive deletion of used accounts.
- pay_dividend: accounting observation and recognition only, no funds transfer; no paid status without authoritative evidence.
- allocate_price: select accounting allocation basis; delegate reusable arithmetic to Common.
- verify_chain: invoke canonical proof verification, not a competing hash algorithm.
- match_transactions: delegate matching evidence to Ledger Services; accounting determines elimination treatment.
- create_company and register_shareholder: compatibility routing to authoritative entity/ownership records; accounting retains capital treatment.
- run_compliance_check: missing evidence is indeterminate, never automatic pass.

These are proposed migration gates, not verified signatures or executed tests. No consumer search was performed. No upstream Rust sources inspected.
