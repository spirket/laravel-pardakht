use std::fmt;

use serde::{Deserialize, Serialize};

/// An amount in rials. [`Money::rial`] and [`Money::toman`] make one, so that no amount is ever
/// without its unit. JSON has it as a number of rials.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Money(i64);

impl Money {
    /// An amount in rials.
    pub const fn rial(amount: i64) -> Self {
        Self(amount)
    }

    /// An amount in tomans, which is ten times as many rials.
    pub const fn toman(amount: i64) -> Self {
        Self(amount * 10)
    }

    /// The amount in rials.
    pub const fn rials(self) -> i64 {
        self.0
    }

    /// The amount in whole tomans, without the rials that are left.
    pub const fn tomans(self) -> i64 {
        self.0 / 10
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} IRR", self.0)
    }
}
