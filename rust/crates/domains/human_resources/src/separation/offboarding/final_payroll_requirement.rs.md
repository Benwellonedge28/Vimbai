<!-- Pending final payroll prerequisite; planned design only, no implementation claimed. -->

# Ownership

This file owns record need for post-exit independent Payroll owner evidence.

# Does not own

This file does not own running payroll or settling wages.

# Invariants

Acknowledged future resignation does not produce final pay; actual exit still requires separate valid Payroll/settlement facts.

# Integration

~~~text
Qualified exit and scoped Payroll approval requirements
   ↓
Pending final payroll prerequisite
   ↓
Offboarding case read
~~~

# Scalability

Track original requirement by case ID.

# Determinism

Pin worker, approved exit scope and period.

# Resource safety

Never infer paid from closure or grant revocation.

# Errors

FinalPayrollUnverified.

# Serialization

Keep exit, requirement and external outcome refs separate.

# Testing

**Proposed; NotRun.** Before exit and after exit without proofs leave no paid state.
