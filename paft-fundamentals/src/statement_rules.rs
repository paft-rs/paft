//! Methods on the statement rows that apply the rows' documented conventions.
//!
//! Each method reads one field. Those that return a [`Money`] negate the field
//! to undo the row's sign convention; see the "Sign convention" section of
//! [`IncomeStatementRow`] and [`CashflowRow`]. A method sharing a name with a
//! field returns the figure in the opposite sign (or another type) from that
//! field.

use paft_decimal::{Decimal, clone_decimal};
use paft_money::Money;

use crate::statements::{BalanceSheetRow, CashflowRow, IncomeStatementRow};

impl IncomeStatementRow {
    /// Cost of revenue as a positive cost. The field
    /// [`cost_of_revenue`](field@Self::cost_of_revenue) is negative, per the
    /// sign convention of this row, so this negates it. It negates instead of
    /// taking `abs()` so that an unexpected positive field value stays visible
    /// as a negative cost instead of passing for a real one.
    #[must_use]
    pub fn cost_of_revenue(&self) -> Option<Money> {
        let amount = self.cost_of_revenue.as_ref()?;
        Some(-amount)
    }

    /// Interest expense as a positive cost. The field
    /// [`interest_expense`](field@Self::interest_expense) is negative, per the
    /// sign convention of this row, so this negates it. It negates instead of
    /// taking `abs()` so that an unexpected positive field value stays visible
    /// as a negative cost instead of passing for a real one.
    #[must_use]
    pub fn interest_expense(&self) -> Option<Money> {
        let amount = self.interest_expense.as_ref()?;
        Some(-amount)
    }

    /// Income tax expense as a positive cost, and a tax benefit as a negative
    /// one. The field [`income_tax_expense`](field@Self::income_tax_expense)
    /// is negative for an expense, per the sign convention of this row, so this
    /// negates it. It negates instead of taking `abs()` so that the sign of a
    /// benefit stays visible.
    #[must_use]
    pub fn tax_expense(&self) -> Option<Money> {
        let amount = self.income_tax_expense.as_ref()?;
        Some(-amount)
    }

    /// Income statement depreciation and amortization as a positive cost. The
    /// field [`depreciation_and_amortization`](field@Self::depreciation_and_amortization)
    /// is negative, per the sign convention of this row, so this negates it. It
    /// negates instead of taking `abs()` so that an unexpected positive field
    /// value stays visible as a negative cost instead of passing for a real
    /// one.
    #[must_use]
    pub fn da_income(&self) -> Option<Money> {
        let amount = self.depreciation_and_amortization.as_ref()?;
        Some(-amount)
    }

    /// Research and development as a positive cost. The field
    /// [`research_and_development`](field@Self::research_and_development) is
    /// negative, per the sign convention of this row, so this negates it. It
    /// negates instead of taking `abs()` so that an unexpected positive field
    /// value stays visible as a negative cost instead of passing for a real
    /// one.
    #[must_use]
    pub fn research_and_development(&self) -> Option<Money> {
        let amount = self.research_and_development.as_ref()?;
        Some(-amount)
    }

    /// Diluted weighted-average shares over the period as a plain [`Decimal`],
    /// the value of the [`QuantityAmount`](paft_money::QuantityAmount) field
    /// [`diluted_average_shares`](field@Self::diluted_average_shares).
    #[must_use]
    pub fn diluted_average_shares(&self) -> Option<Decimal> {
        Some(clone_decimal(
            self.diluted_average_shares.as_ref()?.as_decimal(),
        ))
    }
}

impl BalanceSheetRow {
    /// Shares outstanding at the balance sheet date as a [`Decimal`], the
    /// value of the integer field
    /// [`shares_outstanding`](field@Self::shares_outstanding).
    #[must_use]
    pub fn shares_outstanding(&self) -> Option<Decimal> {
        Some(Decimal::from(self.shares_outstanding?))
    }
}

impl CashflowRow {
    /// Capital expenditures as a positive payment. The field
    /// [`capital_expenditures`](field@Self::capital_expenditures) is negative
    /// when cash was spent, per the sign convention of this row, so this
    /// negates it. It negates instead of taking `abs()` so that an unexpected
    /// positive field value stays visible as a negative payment instead of
    /// passing for a real one.
    #[must_use]
    pub fn capex(&self) -> Option<Money> {
        let amount = self.capital_expenditures.as_ref()?;
        Some(-amount)
    }

    /// Cash dividends paid as a positive payment. The field
    /// [`cash_dividends_paid`](field@Self::cash_dividends_paid) is negative
    /// when cash was distributed, per the sign convention of this row, so this
    /// negates it. It negates instead of taking `abs()` so that an unexpected
    /// positive field value stays visible as a negative payment instead of
    /// passing for a real one.
    #[must_use]
    pub fn dividends_paid(&self) -> Option<Money> {
        let amount = self.cash_dividends_paid.as_ref()?;
        Some(-amount)
    }

    /// Cash paid for acquired businesses as a positive payment. The field
    /// [`purchase_of_business`](field@Self::purchase_of_business) is negative
    /// when cash was spent, per the sign convention of this row, so this
    /// negates it. It negates instead of taking `abs()` so that an unexpected
    /// positive field value, such as cash from a sale, stays visible as a
    /// negative payment instead of passing for a real one.
    #[must_use]
    pub fn acquisitions(&self) -> Option<Money> {
        let amount = self.purchase_of_business.as_ref()?;
        Some(-amount)
    }

    /// Cash paid to repurchase the company's own shares as a positive payment.
    /// The field
    /// [`repurchase_of_capital_stock`](field@Self::repurchase_of_capital_stock)
    /// is negative when cash was spent, per the sign convention of this row,
    /// so this negates it. It negates instead of taking `abs()` so that an
    /// unexpected positive field value stays visible as a negative payment
    /// instead of passing for a real one.
    #[must_use]
    pub fn repurchases(&self) -> Option<Money> {
        let amount = self.repurchase_of_capital_stock.as_ref()?;
        Some(-amount)
    }

    /// The cash a company put into working capital, positive when working
    /// capital grew. The field
    /// [`change_in_working_capital`](field@Self::change_in_working_capital) is
    /// the adjustment's effect on operating cash flow, negative when working
    /// capital grew and consumed cash, so this negates it. It negates instead
    /// of taking `abs()` so that a shrinking working capital stays visible as
    /// a negative investment.
    #[must_use]
    pub fn investment_in_working_capital(&self) -> Option<Money> {
        let amount = self.change_in_working_capital.as_ref()?;
        Some(-amount)
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use paft_money::{Currency, IsoCurrency, QuantityAmount};
    use serde_json::from_str;

    use super::*;

    fn usd(amount: i64) -> Money {
        Money::new(Decimal::from(amount), Currency::Iso(IsoCurrency::USD)).unwrap()
    }

    /// A row with only its period set; every figure is missing.
    fn income() -> IncomeStatementRow {
        from_str(r#"{"period":"2025"}"#).unwrap()
    }

    fn balance_sheet() -> BalanceSheetRow {
        from_str(r#"{"period":"2025"}"#).unwrap()
    }

    fn cashflow() -> CashflowRow {
        from_str(r#"{"period":"2025"}"#).unwrap()
    }

    fn income_expenses(
        cost: Option<Money>,
        interest: Option<Money>,
        tax: Option<Money>,
        da: Option<Money>,
    ) -> IncomeStatementRow {
        IncomeStatementRow {
            cost_of_revenue: cost,
            interest_expense: interest,
            income_tax_expense: tax,
            depreciation_and_amortization: da,
            ..income()
        }
    }

    #[test]
    fn expense_methods_turn_reported_negative_expenses_into_positive_costs() {
        let is = income_expenses(
            Some(usd(-300)),
            Some(usd(-40)),
            Some(usd(-25)),
            Some(usd(-60)),
        );
        assert_eq!(is.cost_of_revenue(), Some(usd(300)));
        assert_eq!(is.interest_expense(), Some(usd(40)));
        assert_eq!(is.tax_expense(), Some(usd(25)));
        assert_eq!(is.da_income(), Some(usd(60)));
    }

    #[test]
    fn expense_methods_keep_a_reported_credit_as_a_negative_cost() {
        let is = income_expenses(Some(usd(300)), Some(usd(40)), Some(usd(25)), Some(usd(60)));
        assert_eq!(is.cost_of_revenue(), Some(usd(-300)));
        assert_eq!(is.interest_expense(), Some(usd(-40)));
        assert_eq!(is.tax_expense(), Some(usd(-25)));
        assert_eq!(is.da_income(), Some(usd(-60)));
    }

    #[test]
    fn expense_methods_none_when_missing() {
        let is = income_expenses(None, None, None, None);
        assert_eq!(is.cost_of_revenue(), None);
        assert_eq!(is.interest_expense(), None);
        assert_eq!(is.tax_expense(), None);
        assert_eq!(is.da_income(), None);
    }

    #[test]
    fn research_and_development_turns_the_reported_expense_into_a_positive_cost() {
        // AVGO fiscal 2025, as cached on 2026-12-12.
        let is = IncomeStatementRow {
            research_and_development: Some(usd(-10_977_000_000)),
            ..income()
        };
        assert_eq!(is.research_and_development(), Some(usd(10_977_000_000)));
        let credit = IncomeStatementRow {
            research_and_development: Some(usd(5)),
            ..income()
        };
        assert_eq!(credit.research_and_development(), Some(usd(-5)));
        assert_eq!(income().research_and_development(), None);
    }

    #[test]
    fn diluted_average_shares_reads_its_field_as_a_decimal() {
        let shares = Decimal::from_str("12230000000.5").unwrap();
        let is = IncomeStatementRow {
            diluted_average_shares: Some(QuantityAmount::from_decimal(shares.clone()).unwrap()),
            ..income()
        };
        assert_eq!(is.diluted_average_shares(), Some(shares));
        assert_eq!(income().diluted_average_shares(), None);
    }

    #[test]
    fn shares_outstanding_reads_its_field_as_a_decimal() {
        let bs = BalanceSheetRow {
            shares_outstanding: Some(12_230_000_000),
            ..balance_sheet()
        };
        assert_eq!(
            bs.shares_outstanding(),
            Some(Decimal::from(12_230_000_000_u64))
        );
        assert_eq!(balance_sheet().shares_outstanding(), None);
    }

    fn cashflow_with(capital_expenditures: Money, cash_dividends_paid: Money) -> CashflowRow {
        CashflowRow {
            capital_expenditures: Some(capital_expenditures),
            cash_dividends_paid: Some(cash_dividends_paid),
            ..cashflow()
        }
    }

    #[test]
    fn capex_and_dividends_paid_turn_reported_outflows_into_positive_payments() {
        let cf = cashflow_with(usd(-50), usd(-20));
        assert_eq!(cf.capex(), Some(usd(50)));
        assert_eq!(cf.dividends_paid(), Some(usd(20)));
    }

    #[test]
    fn capex_and_dividends_paid_keep_an_unexpected_inflow_as_a_negative_payment() {
        let cf = cashflow_with(usd(50), usd(20));
        assert_eq!(cf.capex(), Some(usd(-50)));
        assert_eq!(cf.dividends_paid(), Some(usd(-20)));
    }

    #[test]
    fn capex_and_dividends_paid_none_when_missing() {
        assert_eq!(cashflow().capex(), None);
        assert_eq!(cashflow().dividends_paid(), None);
    }

    // AVGO fiscal 2024: the VMware acquisition, repurchases and the change in working
    // capital as Yahoo reports them, negative for cash spent.
    fn avgo_2024_cashflow() -> CashflowRow {
        CashflowRow {
            purchase_of_business: Some(usd(-25_978_000_000)),
            repurchase_of_capital_stock: Some(usd(-12_392_000_000)),
            change_in_working_capital: Some(usd(-4_637_000_000)),
            ..cashflow_with(usd(-548_000_000), usd(-9_814_000_000))
        }
    }

    #[test]
    fn cash_flow_outflows_become_positive_amounts_paid_or_invested() {
        let cf = avgo_2024_cashflow();
        assert_eq!(cf.acquisitions(), Some(usd(25_978_000_000)));
        assert_eq!(cf.repurchases(), Some(usd(12_392_000_000)));
        assert_eq!(cf.investment_in_working_capital(), Some(usd(4_637_000_000)));
    }

    #[test]
    fn cash_flow_inflows_stay_visible_as_negative_amounts_paid_or_invested() {
        // GOOG fiscal 2025's working capital shrank, adding $618M to operating cash flow.
        let cf = CashflowRow {
            purchase_of_business: Some(usd(30)),
            repurchase_of_capital_stock: Some(usd(20)),
            change_in_working_capital: Some(usd(618_000_000)),
            ..avgo_2024_cashflow()
        };
        assert_eq!(cf.acquisitions(), Some(usd(-30)));
        assert_eq!(cf.repurchases(), Some(usd(-20)));
        assert_eq!(cf.investment_in_working_capital(), Some(usd(-618_000_000)));
    }

    #[test]
    fn cash_flow_methods_none_when_missing() {
        let cf = cashflow();
        assert_eq!(cf.acquisitions(), None);
        assert_eq!(cf.repurchases(), None);
        assert_eq!(cf.investment_in_working_capital(), None);
    }
}
