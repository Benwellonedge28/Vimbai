//! VAT return: output tax less input tax, with the sales analysis a return needs.

use serde::{Deserialize, Serialize};

use vimbai_common::money::two_places;
use vimbai_common::Money;

/// Standard rate used when a transaction does not state one, in hundredths.
pub const VAT_STANDARD_RATE: i64 = 15;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VatTransaction {
    pub description: String,
    pub amount: Money,
    pub vat_rate: Money,
    /// `standard`, `zero_rated`, `exempt`.
    pub transaction_type: String,
}

impl VatTransaction {
    pub fn new(description: &str, amount: Money, transaction_type: &str) -> VatTransaction {
        VatTransaction {
            description: description.to_string(),
            amount,
            vat_rate: Money::from_i64(VAT_STANDARD_RATE).over(&Money::from_i64(100)),
            transaction_type: transaction_type.to_string(),
        }
    }

    pub fn with_rate(mut self, rate: Money) -> VatTransaction {
        self.vat_rate = rate;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VatReturnRequest {
    pub company_id: String,
    pub tax_period: String,
    pub input_transactions: Vec<VatTransaction>,
    pub output_transactions: Vec<VatTransaction>,
}

impl VatReturnRequest {
    pub fn new(company_id: &str, tax_period: &str) -> VatReturnRequest {
        VatReturnRequest {
            company_id: company_id.to_string(),
            tax_period: tax_period.to_string(),
            input_transactions: Vec::new(),
            output_transactions: Vec::new(),
        }
    }

    pub fn with_outputs(mut self, transactions: Vec<VatTransaction>) -> VatReturnRequest {
        self.output_transactions = transactions;
        self
    }

    pub fn with_inputs(mut self, transactions: Vec<VatTransaction>) -> VatReturnRequest {
        self.input_transactions = transactions;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VatReturn {
    pub company_id: String,
    pub tax_period: String,
    #[serde(serialize_with = "two_places")]
    pub total_output_vat: Money,
    #[serde(serialize_with = "two_places")]
    pub total_input_vat: Money,
    #[serde(serialize_with = "two_places")]
    pub net_vat_payable: Money,
    #[serde(serialize_with = "two_places")]
    pub net_vat_refundable: Money,
    #[serde(serialize_with = "two_places")]
    pub standard_rated_sales: Money,
    #[serde(serialize_with = "two_places")]
    pub zero_rated_sales: Money,
    #[serde(serialize_with = "two_places")]
    pub exempt_sales: Money,
    #[serde(serialize_with = "two_places")]
    pub standard_rated_purchases: Money,
    #[serde(serialize_with = "two_places")]
    pub vat_due_to_authority: Money,
}

/// Prepare a return.
///
/// Preserved quirk: VAT is charged at the line's rate whatever its type, so a
/// zero-rated line with the default rate still contributes output tax. The
/// service did this and the ZIMRA return it mirrors relies on the caller
/// setting the rate; the classification only drives the sales analysis.
pub fn prepare(request: &VatReturnRequest) -> VatReturn {
    // the amounts of one type, or of whatever is neither of two types
    let of = |lines: &[VatTransaction], wanted: fn(&str) -> bool| {
        let lines = lines.iter().filter(|line| wanted(&line.transaction_type));
        Money::sum(lines.map(|line| &line.amount))
    };
    let tax = |lines: &[VatTransaction]| {
        let taxes = lines.iter().map(|line| line.amount.times(&line.vat_rate));
        Money::sum(&taxes.collect::<Vec<_>>())
    };
    let (sales, purchases) = (&request.output_transactions, &request.input_transactions);
    let total_output_vat = tax(sales);
    let total_input_vat = tax(purchases);
    let net = total_output_vat.minus(&total_input_vat);

    VatReturn {
        company_id: request.company_id.clone(),
        tax_period: request.tax_period.clone(),
        total_output_vat,
        total_input_vat,
        net_vat_payable: net.max_zero(),
        net_vat_refundable: net.negate().max_zero(),
        standard_rated_sales: of(sales, |kind| kind == "standard"),
        zero_rated_sales: of(sales, |kind| kind == "zero_rated"),
        exempt_sales: of(sales, |kind| kind != "standard" && kind != "zero_rated"),
        standard_rated_purchases: of(purchases, |kind| kind == "standard"),
        vat_due_to_authority: net.max_zero(),
    }
}
