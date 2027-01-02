//! What a balance is: an opening, a closing or a movement, on which side it reads positive, and in which currency.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    Opening,
    Movement,
    Closing,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Basis {
    pub measure: Measure,
    pub debit_normal: bool,
    pub currency: String,
}
