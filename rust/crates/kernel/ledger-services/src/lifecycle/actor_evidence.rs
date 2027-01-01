//! Who made a move: the signed-in user the store knows, not a name the request carries. A request may also name who it records as
//! having decided; that is kept apart.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    pub signed_in: String,
    pub recorded_as: Option<String>,
}
