# Concurrency order vectors

`vectors.json` holds orders in which postings and a close against one period committed, each step with the period edition it read, and
which steps must be accepted. They were worked out by hand from the rule that whichever commits first decides. `tests/concurrency_contracts.rs`
replays each order.
