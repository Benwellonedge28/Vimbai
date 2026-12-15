# Migration gates 122

Unexecuted acceptance scenarios:

1. Unknown chart profile must not silently select a default; a new profile requires no consumer-specific code.
2. Chart seeding retries preserve account identity and do not overwrite existing accounts.
3. Replayed payroll run produces one recognised effect; conflicting evidence is rejected.
4. Non-monthly fiscal periods resolve using explicit calendar policy and effective date.
5. Closing and concurrent posting cannot bypass authoritative period preconditions.
6. Reopening preserves previous closure and approval history.
7. Two distinct inventory events on the same day remain distinct; replay is idempotent.
8. Year-end close is balanced, atomic and retry-safe; opening continuity is verifiable.

Legacy signatures remain until caller and compiler verification. No new calendar, payroll, inventory or ledger engine. Common and Calculations designs remain frozen. No tests executed.
