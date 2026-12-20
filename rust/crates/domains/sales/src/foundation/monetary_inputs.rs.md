<!-- Monetary input; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify incoming exact typed sales amounts.

# Does not own

This file does not own Common arithmetic or rate issuance.

# Invariants

Reject mixed basis without approved conversion, preserve cents

# Integration

~~~text
API adapter and Common Money
   ↓
Monetary input
   ↓
Quote and order terms
~~~

# Scalability

Process line amounts in one bounded page

# Determinism

Identical exact values reach canonical intent bytes

# Resource safety

Avoid binary float and unchecked conversion

# Errors

Currency mismatch and missing basis separate

# Serialization

Currency and exact decimal text

# Testing

**Proposed; NotRun.** Accept 0.01 plus 0.02 without silent rate
