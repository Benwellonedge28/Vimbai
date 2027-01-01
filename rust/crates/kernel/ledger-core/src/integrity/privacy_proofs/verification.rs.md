# src/integrity/privacy_proofs/verification.rs

## As built, 2027-01-01

Checking a privacy proof: the statement must be bound to the commitment the Book holds, and then the provider checks the proof. With no provider approved, a well-bound statement is still unproven.

| Rule | Where it is tested |
| --- | --- |
| A bound statement stays unproven and an unbound one is refused | `a_bound_statement_stays_unproven_and_an_unbound_one_is_refused` in this file |
