# CHECKPOINT-COVERAGE

**Status:** Proposed / NotRun.

## Source declarations

- [ledger-core/hash_chain--chain_state_from_digests](../batch-026-api/ledger-core/hash_chain--chain_state_from_digests.md)
- [ledger-services/integrity--check_completeness](../batch-026-api/ledger-services/integrity--check_completeness.md)

## Required boundary

Trusted checkpoint speaks to exact scope/cut; caller counts and local hash continuation are complementary but not equivalent evidence.

## Independent acceptance evidence

Withhold complete proof if a required record lies beyond scope or a checkpoint cannot be independently matched, even when caller counts happen to match. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
