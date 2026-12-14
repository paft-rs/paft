//! Money type for representing financial values with currency.

use crate::decimal::{self, Decimal, ToPrimitive};
use crate::error::MoneyError;
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use std::ops::{Add, Div, Mul, Neg, Sub};

#[cfg(feature = "dataframe")]
use df_derive_macros::ToDataFrame;

use crate::currency::Currency;
use crate::exact::{
    CurrencyAmount, canonical_amount_format, checked_add_decimal, checked_div_decimal,
    checked_mul_decimal, checked_sub_decimal, copy_decimal, ensure_same_currency,
};

/// How many units of `to` one unit of `from` buys.
///
/// Construct via [`ExchangeRate::new`], which rejects a rate that is not
/// strictly positive and an identity rate (`from == to`) other than `1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExchangeRate {
    from: Currency,
    to: Currency,
    rate: Decimal,
}

impl ExchangeRate {
    /// Creates an exchange rate from `from` to `to`.
    ///
    /// # Errors
    /// Returns `MoneyError::InvalidExchangeRate` when `rate` is not strictly
    /// positive, or when `from == to` and `rate != 1`.
    pub fn new(from: Currency, to: Currency, rate: Decimal) -> Result<Self, MoneyError> {
        if rate <= decimal::zero() || (from == to && rate != decimal::one()) {
            return Err(MoneyError::InvalidExchangeRate { rate });
        }
        Ok(Self { from, to, rate })
    }

    /// Returns the source currency.
    #[must_use]
    pub const fn from(&self) -> &Currency {
        &self.from
    }

    /// Returns the target currency.
    #[must_use]
    pub const fn to(&self) -> &Currency {
        &self.to
    }

    /// Returns the rate: units of `to` per unit of `from`.
    #[must_use]
    pub fn rate(&self) -> Decimal {
        copy_decimal(&self.rate)
    }
}

/// Represents a financial value with its currency, enforcing safe operations.
///
/// Construct via [`Money::new`]. The amount is kept exactly as given, and
/// every operation keeps the exact result: nothing is rounded to the
/// currency's minor units. Round only when formatting output.
///
/// Arithmetic uses operators on references that return a `Result` instead of
/// panicking: `&a + &b` and `&a - &b` reject a currency mismatch, `&a * d` and
/// `&a / d` scale by a [`Decimal`], and `&a / &b` returns the unitless ratio of
/// two amounts in the same currency. Negation, `-&a`, is the one operator that
/// returns a `Money`, because it cannot fail.
///
/// `Hash` and `PartialEq` compare the numeric value, ignoring trailing zeros,
/// and the currency.
///
/// ```
/// # use paft_money::IsoCurrency;
/// # use paft_money::{Currency, Money};
/// # use paft_decimal::parse_decimal;
/// let usd = Money::new(parse_decimal("12.345").unwrap(), Currency::Iso(IsoCurrency::USD)).unwrap();
/// let json = serde_json::to_string(&usd).unwrap();
/// assert_eq!(json, "{\"amount\":\"12.345\",\"currency\":\"USD\"}");
/// ```
///
/// Deserialization accepts an amount of any precision. It also accepts and
/// ignores a `minor_units` key, which earlier versions wrote.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
pub struct Money {
    /// The numeric value.
    #[serde(with = "paft_decimal::serde::canonical_str")]
    amount: Decimal,
    /// The currency.
    #[cfg_attr(feature = "dataframe", df_derive(as_str))]
    currency: Currency,
}

impl Hash for Money {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.currency.hash(state);
        // Hash a canonical numeric representation so equal values that differ
        // only in trailing zeros hash alike, matching `PartialEq`.
        decimal::to_canonical_string(&self.amount).hash(state);
    }
}

impl Money {
    /// Creates a new `Money` instance holding `amount` exactly.
    ///
    /// # Errors
    /// Returns `MoneyError::MetadataNotFound` when metadata is not registered for a custom currency.
    #[cfg_attr(feature = "tracing", tracing::instrument(level = "debug", err))]
    pub fn new(amount: Decimal, currency: Currency) -> Result<Self, MoneyError> {
        currency.decimal_places()?;
        Ok(Self { amount, currency })
    }

    /// Returns the amount as a [`Decimal`].
    ///
    /// The value is cloned from the internal representation. Cloning is a
    /// cheap copy with the default backend, but incurs an
    /// allocation proportional to the number of digits when the `bigdecimal`
    /// feature is enabled.
    #[must_use]
    pub fn amount(&self) -> Decimal {
        copy_decimal(&self.amount)
    }

    /// Returns the `Currency`.
    #[must_use]
    pub const fn currency(&self) -> &Currency {
        &self.currency
    }

    /// Returns the amount as a lossy `f64`, or `None` if the decimal backend cannot convert it.
    #[must_use]
    pub fn to_f64(&self) -> Option<f64> {
        self.amount.to_f64()
    }

    /// Converts this amount with `rate`: `amount × rate` in `rate.to()`, unrounded.
    ///
    /// # Errors
    /// - [`MoneyError::IncompatibleExchangeRate`] when this amount isn't in `rate.from()`.
    /// - [`MoneyError::ConversionError`] when the product overflows the active
    ///   decimal backend (only possible under `rust_decimal`).
    pub fn convert(&self, rate: &ExchangeRate) -> Result<Self, MoneyError> {
        if self.currency != rate.from {
            return Err(MoneyError::IncompatibleExchangeRate {
                from: rate.from.clone(),
                to: rate.to.clone(),
                money_currency: self.currency.clone(),
            });
        }
        Ok(Self {
            amount: checked_mul_decimal(&self.amount, &rate.rate)?,
            currency: rate.to.clone(),
        })
    }

    fn with_amount(&self, amount: Decimal) -> Self {
        Self {
            amount,
            currency: self.currency.clone(),
        }
    }
}

impl CurrencyAmount for Money {
    fn raw_amount(&self) -> &Decimal {
        &self.amount
    }

    fn raw_currency(&self) -> &Currency {
        &self.currency
    }
}

impl std::fmt::Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&canonical_amount_format(self))
    }
}

impl<'a> Add<&'a Money> for &'a Money {
    type Output = Result<Money, MoneyError>;

    /// Adds two amounts of the same currency.
    ///
    /// # Errors
    /// - [`MoneyError::CurrencyMismatch`] when the operands use different currencies.
    /// - [`MoneyError::ConversionError`] when the sum overflows the active
    ///   decimal backend (only possible under `rust_decimal`).
    fn add(self, rhs: &'a Money) -> Self::Output {
        ensure_same_currency(&self.currency, &rhs.currency)?;
        Ok(self.with_amount(checked_add_decimal(&self.amount, &rhs.amount)?))
    }
}

impl<'a> Sub<&'a Money> for &'a Money {
    type Output = Result<Money, MoneyError>;

    /// Subtracts an amount of the same currency.
    ///
    /// # Errors
    /// - [`MoneyError::CurrencyMismatch`] when the operands use different currencies.
    /// - [`MoneyError::ConversionError`] when the difference overflows the
    ///   active decimal backend (only possible under `rust_decimal`).
    fn sub(self, rhs: &'a Money) -> Self::Output {
        ensure_same_currency(&self.currency, &rhs.currency)?;
        Ok(self.with_amount(checked_sub_decimal(&self.amount, &rhs.amount)?))
    }
}

impl Mul<Decimal> for &Money {
    type Output = Result<Money, MoneyError>;

    /// Multiplies the amount by a scalar, keeping the currency.
    ///
    /// # Errors
    /// [`MoneyError::ConversionError`] when the product overflows the active
    /// decimal backend (only possible under `rust_decimal`).
    fn mul(self, rhs: Decimal) -> Self::Output {
        Ok(self.with_amount(checked_mul_decimal(&self.amount, &rhs)?))
    }
}

impl Neg for &Money {
    type Output = Money;

    /// The same amount with its sign reversed, in the same currency.
    fn neg(self) -> Money {
        self.with_amount(-&self.amount)
    }
}

impl Div<Decimal> for &Money {
    type Output = Result<Money, MoneyError>;

    /// Divides the amount by a scalar, keeping the currency.
    ///
    /// # Errors
    /// - [`MoneyError::DivisionByZero`] when `rhs` is zero.
    /// - [`MoneyError::ConversionError`] when the quotient overflows the
    ///   active decimal backend (only possible under `rust_decimal`).
    fn div(self, rhs: Decimal) -> Self::Output {
        Ok(self.with_amount(checked_div_decimal(&self.amount, &rhs)?))
    }
}

impl<'a> Div<&'a Money> for &'a Money {
    type Output = Result<Decimal, MoneyError>;

    /// Divides two amounts of the same currency, returning the unitless ratio.
    ///
    /// # Errors
    /// - [`MoneyError::CurrencyMismatch`] when the operands use different currencies.
    /// - [`MoneyError::DivisionByZero`] when `rhs` has a zero amount.
    /// - [`MoneyError::ConversionError`] when the quotient overflows the
    ///   active decimal backend (only possible under `rust_decimal`).
    fn div(self, rhs: &'a Money) -> Self::Output {
        ensure_same_currency(&self.currency, &rhs.currency)?;
        checked_div_decimal(&self.amount, &rhs.amount)
    }
}
