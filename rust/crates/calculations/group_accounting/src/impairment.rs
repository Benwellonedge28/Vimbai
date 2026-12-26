//! Goodwill impairment: the higher of fair value and value in use, applied to the
//! goodwill first.

use serde::{Deserialize, Serialize};

use vimbai_common::Money;

use crate::consolidation::two_places;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cgu {
    pub cgu_id: String,
    pub name: String,
    pub carrying_value: Money,
    pub goodwill_allocated: Money,
    pub fair_value: Money,
    pub value_in_use: Money,
}

impl Cgu {
    pub fn new(cgu_id: &str, name: &str, carrying_value: Money) -> Cgu {
        Cgu {
            cgu_id: cgu_id.to_string(),
            name: name.to_string(),
            carrying_value,
            goodwill_allocated: Money::zero(),
            fair_value: Money::zero(),
            value_in_use: Money::zero(),
        }
    }

    pub fn with_goodwill(mut self, goodwill_allocated: Money) -> Cgu {
        self.goodwill_allocated = goodwill_allocated;
        self
    }

    pub fn with_recoverable(mut self, fair_value: Money, value_in_use: Money) -> Cgu {
        self.fair_value = fair_value;
        self.value_in_use = value_in_use;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TestMethod {
    HigherOf,
    FairValueOnly,
    ViuOnly,
}

impl TestMethod {
    pub fn parse(text: &str) -> TestMethod {
        match text {
            "fair_value_only" => TestMethod::FairValueOnly,
            "viu_only" => TestMethod::ViuOnly,
            _ => TestMethod::HigherOf,
        }
    }

    pub fn value(self) -> &'static str {
        match self {
            TestMethod::HigherOf => "higher_of",
            TestMethod::FairValueOnly => "fair_value_only",
            TestMethod::ViuOnly => "viu_only",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImpairmentRequest {
    pub company_id: String,
    pub fiscal_year: i32,
    pub cgu: Cgu,
    pub test_method: TestMethod,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ImpairmentResult {
    pub company_id: String,
    pub fiscal_year: i32,
    pub cgu_name: String,
    #[serde(serialize_with = "two_places")]
    pub carrying_value: Money,
    #[serde(serialize_with = "two_places")]
    pub recoverable_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub impairment_loss: Money,
    #[serde(serialize_with = "two_places")]
    pub goodwill_impaired: Money,
    #[serde(serialize_with = "two_places")]
    pub other_assets_impaired: Money,
    pub test_method: String,
    pub is_impaired: bool,
    #[serde(serialize_with = "two_places")]
    pub post_impairment_carrying: Money,
}

/// Test a cash-generating unit. Goodwill absorbs the loss before other assets,
/// which is the IAS 36 order.
pub fn test(request: &ImpairmentRequest) -> ImpairmentResult {
    let cgu = &request.cgu;
    let recoverable = match request.test_method {
        TestMethod::FairValueOnly => &cgu.fair_value,
        TestMethod::ViuOnly => &cgu.value_in_use,
        TestMethod::HigherOf if cgu.fair_value > cgu.value_in_use => &cgu.fair_value,
        TestMethod::HigherOf => &cgu.value_in_use,
    };

    let impairment = cgu.carrying_value.minus(recoverable).max_zero();
    let goodwill_impaired = if impairment < cgu.goodwill_allocated {
        impairment.clone()
    } else {
        cgu.goodwill_allocated.clone()
    };

    ImpairmentResult {
        company_id: request.company_id.clone(),
        fiscal_year: request.fiscal_year,
        cgu_name: request.cgu.name.clone(),
        carrying_value: cgu.carrying_value.clone(),
        recoverable_amount: recoverable.clone(),
        other_assets_impaired: impairment.minus(&goodwill_impaired),
        goodwill_impaired,
        test_method: request.test_method.value().to_string(),
        is_impaired: !impairment.is_zero(),
        post_impairment_carrying: cgu.carrying_value.minus(&impairment),
        impairment_loss: impairment,
    }
}
