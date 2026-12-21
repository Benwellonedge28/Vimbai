<!-- Restricted fiscal currency grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns exact money classified by restriction and basis.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Do not sum incompatible currencies or fold restricted amounts into availability.

# Integration

~~~text
Currency basis and restriction owners
   ↓
Restricted fiscal currency grouping
   ↓
Fiscal availability view
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

currency, amount, restriction, effective_cut

# Testing

**Proposed; NotRun.** USD100 available and EUR100 restricted remain separate; no available200 displayed.
