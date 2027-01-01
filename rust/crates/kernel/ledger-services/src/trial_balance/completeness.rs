//! Whether a trial balance covers the whole Book or a part of it. A page, a selection of accounts or a view with some accounts hidden is
//! a part, whatever it adds up to.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    WholeBook,
    Part,
}
