//! Financial statements and calendar types under `paft_fundamentals::statements`.

use serde::{Deserialize, Serialize};

use chrono::{DateTime, NaiveDate, Utc};
#[cfg(feature = "dataframe")]
use df_derive_macros::ToDataFrame;
use paft_decimal::Decimal;
use paft_domain::ReportingPeriod;
use paft_money::{Money, Price, QuantityAmount};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
/// Income statement row.
///
/// # Sign convention
///
/// Expense lines on this struct - [`Self::cost_of_revenue`],
/// [`Self::research_and_development`],
/// [`Self::selling_general_and_administrative`],
/// [`Self::operating_expenses`], [`Self::interest_expense`],
/// [`Self::income_tax_expense`], and [`Self::depreciation_and_amortization`] -
/// are **negative**. A line is added to reach the line below it, the same way
/// outflows are negative on [`CashflowRow`]: for example `gross_profit =
/// total_revenue + cost_of_revenue`. A positive expense value is a credit,
/// such as a tax benefit.
///
/// To read an expense as a positive cost, call the method that negates it:
/// [`Self::cost_of_revenue()`], [`Self::interest_expense()`],
/// [`Self::research_and_development()`], [`Self::tax_expense()`] (for
/// [`Self::income_tax_expense`]) and [`Self::da_income()`] (for
/// [`Self::depreciation_and_amortization`]). A credit stays visible as a
/// negative cost. [`Self::diluted_average_shares()`] returns its field as a
/// plain decimal.
///
/// The unusual-item fields and [`Self::stock_based_compensation`] follow their
/// source's own convention instead; see each field.
///
/// Result lines ([`Self::operating_income`], [`Self::pretax_income`],
/// [`Self::net_income_from_continuing_operations`], [`Self::net_income`], and
/// the rest) are signed, and are negative for a loss-making period.
///
/// # Reported vs. derived fields
///
/// The following are *derived* or *aggregate* values, carried as reported by
/// the source and never computed, reconciled, or validated by `paft`:
///
/// - [`Self::operating_expenses`] - aggregate of the operating expense lines.
/// - [`Self::ebit`] and [`Self::ebitda`] - unadjusted earnings measures; see
///   the boundary defined below.
/// - [`Self::net_income_common_stockholders`] - net income after preferred
///   dividends and minority interest, with source-specific deductions.
/// - [`Self::normalized_net_income`] - net income with the items the source
///   labels unusual removed.
/// - [`Self::total_unusual_items`] and [`Self::tax_effect_of_unusual_items`] -
///   the source's own classification of one-off items.
///
/// Recompute from the component line items when you need a value consistent
/// with the rest of the row; use the derived field when you want what the
/// source published.
///
/// # What `ebit` and `ebitda` mean here
///
/// These two fields carry the **unadjusted** measures only, defined against
/// the other fields of this row:
///
/// - [`Self::ebit`] is earnings before interest and taxes:
///   `pretax_income - interest_expense - interest_income`, where
///   `interest_expense` is negative.
/// - [`Self::ebitda`] is [`Self::ebit`] minus
///   [`Self::depreciation_and_amortization`], which is negative.
///
/// A value a source reports under those definitions belongs here, even where
/// it does not reconcile exactly to this row's own line items - sources draw
/// the line between operating and non-operating items differently, and `paft`
/// carries what was published rather than recomputing it. The definitions
/// above fix *which measure* the field holds; they are not an identity `paft`
/// enforces.
///
/// What does **not** belong here is any *adjusted* measure - "Adjusted
/// EBITDA", "EBITDA before exceptional items", and similar - that applies
/// exclusions or add-backs beyond interest, taxes, depreciation, and
/// amortization. Add-backs for stock-based compensation, restructuring
/// charges, impairments, litigation settlements, acquisition costs, or other
/// items a source labels one-off are provider-specific and mutually
/// incomparable. Carry them as provider metadata, or under a distinct field
/// name that says which adjustment it is - never in [`Self::ebit`] or
/// [`Self::ebitda`], where they would silently make rows from different
/// sources non-comparable.
pub struct IncomeStatementRow {
    /// Financial period with structured variants and extensible fallback.
    #[cfg_attr(feature = "dataframe", df_derive(as_string))]
    pub period: ReportingPeriod,
    /// Total revenue.
    pub total_revenue: Option<Money>,
    /// Cost of revenue (cost of goods sold), negative:
    /// `gross_profit = total_revenue + cost_of_revenue`.
    pub cost_of_revenue: Option<Money>,
    /// Gross profit.
    pub gross_profit: Option<Money>,
    /// Research and development expense, negative.
    pub research_and_development: Option<Money>,
    /// Selling, general, and administrative expense, negative.
    pub selling_general_and_administrative: Option<Money>,
    /// Operating expenses, **excluding** cost of revenue.
    ///
    /// This is the aggregate of the operating expense lines below gross profit
    /// (research and development, selling/general/administrative, and any other
    /// operating expenses), so the intended identity is:
    ///
    /// `gross_profit + operating_expenses = operating_income`
    ///
    /// Providers that publish a "total expenses" figure inclusive of cost of
    /// revenue may take `cost_of_revenue` out of it to obtain this field, but only
    /// where the remainder is in fact the operating expense aggregate above -
    /// that is, where the provider's total covers cost of revenue plus the
    /// operating expense lines and nothing else. Totals that also fold in
    /// non-operating items (interest expense, income tax, other expense) do
    /// not reduce to `operating_expenses` that way; leave this field `None`
    /// rather than mapping such a figure into it.
    ///
    /// Negative, and an aggregate as reported; see the struct-level notes on
    /// signs and derived fields.
    pub operating_expenses: Option<Money>,
    /// Operating income.
    pub operating_income: Option<Money>,
    /// Interest income, usually **positive**; Yahoo sends a negative value
    /// for a few periods (CDLR). Yahoo sends it for most companies other than
    /// banks and insurers.
    pub interest_income: Option<Money>,
    /// Net interest income, a bank's interest income less its interest
    /// expense, **positive** when interest earned exceeds interest paid.
    /// Yahoo sends it only for banks.
    pub net_interest_income: Option<Money>,
    /// Interest expense, negative.
    pub interest_expense: Option<Money>,
    /// Earnings before interest and taxes, **unadjusted**:
    /// `pretax_income - interest_expense - interest_income`.
    ///
    /// Carried as reported. Adjusted variants with further exclusions or
    /// add-backs do not belong here; see the struct-level note on what `ebit`
    /// and `ebitda` mean.
    pub ebit: Option<Money>,
    /// Earnings before interest, taxes, depreciation, and amortization,
    /// **unadjusted**: [`Self::ebit`] minus
    /// [`Self::depreciation_and_amortization`], which is negative.
    ///
    /// Carried as reported. "Adjusted EBITDA" and similar measures that add
    /// back stock-based compensation, restructuring, impairments, or other
    /// items do not belong here; see the struct-level note on what `ebit` and
    /// `ebitda` mean.
    pub ebitda: Option<Money>,
    /// Pretax income.
    pub pretax_income: Option<Money>,
    /// Income tax expense (provision for income taxes), negative for an expense
    /// and positive for a tax benefit.
    pub income_tax_expense: Option<Money>,
    /// Depreciation and amortization recognized on the income statement,
    /// negative like the other expense lines.
    /// [`CashflowRow::depreciation_and_amortization`] is the same amount,
    /// positive, as an add-back within operating cash flow.
    pub depreciation_and_amortization: Option<Money>,
    /// Net income from continuing operations, before minority interests and
    /// preferred dividends are subtracted.
    pub net_income_from_continuing_operations: Option<Money>,
    /// Net income including the share of non-controlling (minority)
    /// interests: [`Self::net_income_from_continuing_operations`] plus
    /// discontinued operations and extraordinary items, before minority
    /// interests are subtracted. Signed, negative for a loss.
    ///
    /// Yahoo's `NetIncomeAfterExtraordinaryItemsAndDiscontinuedOperations`;
    /// subtracting minority interests from it gives [`Self::net_income`].
    pub net_income_including_noncontrolling_interests: Option<Money>,
    /// Net income, after minority interests and before preferred dividends.
    pub net_income: Option<Money>,
    /// Net income attributable to common stockholders: [`Self::net_income`]
    /// less preferred dividends and other distributions. Signed, negative for
    /// a loss.
    ///
    /// Derived value as reported; see the struct-level note on derived fields.
    pub net_income_common_stockholders: Option<Money>,
    /// Net income excluding items the provider identifies as unusual, as the
    /// provider computes it.
    ///
    /// Yahoo's `NormalizedIncome` follows Morningstar's convention, where a
    /// cost is positive: [`Self::net_income_from_continuing_operations`] +
    /// [`Self::total_unusual_items`] − [`Self::tax_effect_of_unusual_items`].
    /// Morningstar counts stock-based compensation among the unusual items, so
    /// this figure adds it back. Tenable doesn't use it and computes its own
    /// normalized income from the component fields instead.
    ///
    /// Derived value as reported; see the struct-level note on derived fields.
    pub normalized_net_income: Option<Money>,
    /// The total of the items the provider labels unusual (Yahoo's
    /// `TotalUnusualItems`), signed as Morningstar sends it: a one-off cost is
    /// **positive** and a one-off gain is **negative**, because normalized
    /// income adds the value back.
    pub total_unusual_items: Option<Money>,
    /// The income tax effect of [`Self::total_unusual_items`] (Yahoo's
    /// `TaxEffectOfUnusualItems`), with the same sign as the unusual items it
    /// belongs to: positive for the tax saved on a one-off cost.
    pub tax_effect_of_unusual_items: Option<Money>,
    /// Stock-based compensation, a **positive** amount, the same figure as
    /// [`CashflowRow::stock_based_compensation`].
    pub stock_based_compensation: Option<Money>,
    /// The effective income tax rate the provider calculates for the period,
    /// as a ratio (`0.17` for 17%).
    pub tax_rate: Option<Decimal>,
    /// Basic earnings per share.
    pub basic_eps: Option<Price>,
    /// Diluted earnings per share.
    pub diluted_eps: Option<Price>,
    /// Basic weighted-average shares outstanding over the period.
    ///
    /// Weighted averages are fractional by construction, so this is a
    /// full-precision [`QuantityAmount`] rather than an integer count. For the
    /// point-in-time integral share count see
    /// [`BalanceSheetRow::shares_outstanding`].
    pub basic_average_shares: Option<QuantityAmount>,
    /// Diluted weighted-average shares outstanding over the period.
    ///
    /// Fractional for the same reason as [`Self::basic_average_shares`].
    pub diluted_average_shares: Option<QuantityAmount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
/// Balance sheet row.
///
/// # Reported vs. derived fields
///
/// Most fields are reported line items. The following are *derived* or
/// *aggregate* values: they are carried as reported by the source and are never
/// computed, reconciled, or validated by `paft`.
///
/// - [`Self::total_debt`] - aggregate of short- and long-term debt.
/// - [`Self::cash_and_short_term_investments`] - aggregate that overlaps
///   [`Self::cash`].
/// - [`Self::working_capital`] - `current_assets - current_liabilities`.
/// - [`Self::tangible_book_value`] - `total_equity - goodwill -
///   intangible_assets`.
/// - [`Self::invested_capital`] - the capital provided by shareholders and
///   lenders.
///
/// Sources disagree on what enters each of these (which instruments count as
/// debt, which securities count as short-term investments, whether minority
/// interest is deducted from tangible book value), so a derived field is **not
/// guaranteed** to satisfy the identity above against its sibling fields.
/// Recompute from the component line items when you need a value consistent
/// with the rest of the row; use the derived field when you want what the
/// source published.
pub struct BalanceSheetRow {
    /// Financial period with structured variants and extensible fallback.
    #[cfg_attr(feature = "dataframe", df_derive(as_string))]
    pub period: ReportingPeriod,
    /// Total assets.
    pub total_assets: Option<Money>,
    /// Total liabilities.
    pub total_liabilities: Option<Money>,
    /// Total equity.
    pub total_equity: Option<Money>,
    /// Common stock equity: the equity belonging to common shareholders,
    /// [`Self::total_equity`] less preferred stock. Signed, negative when the
    /// company has a shareholders' deficit.
    pub common_stock_equity: Option<Money>,
    /// Cash and cash equivalents.
    pub cash: Option<Money>,
    /// Long-term debt.
    pub long_term_debt: Option<Money>,
    /// Shares outstanding.
    pub shares_outstanding: Option<u64>,
    /// Common shares held in treasury, a **positive** share count; zero for a
    /// company that holds none.
    pub treasury_shares: Option<u64>,
    /// Total current assets.
    pub current_assets: Option<Money>,
    /// Total current liabilities.
    pub current_liabilities: Option<Money>,
    /// Accounts receivable, net.
    pub accounts_receivable: Option<Money>,
    /// Inventory.
    pub inventory: Option<Money>,
    /// Accounts payable.
    pub accounts_payable: Option<Money>,
    /// Property, plant, and equipment, net of accumulated depreciation.
    pub net_property_plant_equipment: Option<Money>,
    /// Goodwill.
    pub goodwill: Option<Money>,
    /// Intangible assets excluding goodwill.
    pub intangible_assets: Option<Money>,
    /// Total debt (short-term and long-term combined).
    ///
    /// Aggregate as reported; see the struct-level note on derived fields.
    pub total_debt: Option<Money>,
    /// Current portion of debt due within one year.
    pub current_debt: Option<Money>,
    /// Cash, cash equivalents, and short-term investments.
    ///
    /// Aggregate as reported and overlapping [`Self::cash`]; see the
    /// struct-level note on derived fields.
    pub cash_and_short_term_investments: Option<Money>,
    /// Other current assets not separately itemized.
    pub other_current_assets: Option<Money>,
    /// Other current liabilities not separately itemized.
    pub other_current_liabilities: Option<Money>,
    /// Retained earnings.
    pub retained_earnings: Option<Money>,
    /// Common stock par/stated value.
    pub common_stock: Option<Money>,
    /// Treasury stock.
    ///
    /// # Sign convention
    ///
    /// A contra-equity account, carried **negative**, as the equity section
    /// presents it: it reduces [`Self::total_equity`], so a company holding
    /// repurchased shares reports a negative value here and zero or `None`
    /// otherwise. Providers that publish treasury stock as an unsigned
    /// magnitude must negate it before mapping into this field.
    pub treasury_stock: Option<Money>,
    /// Minority (non-controlling) interest: the equity in subsidiaries that
    /// belongs to other shareholders, **positive** for an interest they own.
    /// `None` for a company that has none. It is not part of
    /// [`Self::total_equity`], the parent's stockholders' equity.
    pub minority_interest: Option<Money>,
    /// Working capital, conceptually `current_assets - current_liabilities`.
    /// Signed: negative when current liabilities exceed current assets.
    ///
    /// Derived value as reported; see the struct-level note on derived fields.
    pub working_capital: Option<Money>,
    /// Tangible book value, conceptually `total_equity - goodwill -
    /// intangible_assets`.
    ///
    /// Signed: negative when goodwill and intangible assets exceed equity.
    /// Yahoo's figure includes preferred stock.
    ///
    /// Derived value as reported; see the struct-level note on derived fields.
    pub tangible_book_value: Option<Money>,
    /// Invested capital, as the source defines it, **positive**.
    ///
    /// Yahoo's figure is total equity including minority interest plus total
    /// debt. For banks its total debt includes customer deposits, so the figure
    /// is many times equity.
    ///
    /// Derived value as reported; see the struct-level note on derived fields.
    pub invested_capital: Option<Money>,
    /// When the company's debt falls due, from the debt maturity table of its
    /// annual or quarterly report.
    pub debt_maturities: Option<MaturitySchedule>,
    /// When the company's operating lease payments fall due, from the lease
    /// maturity table of its annual or quarterly report.
    pub operating_lease_maturities: Option<MaturitySchedule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
/// The amounts due in each year after the balance sheet date, as the
/// maturity table of an annual or quarterly report lists them.
///
/// Every amount is **zero or positive**. A source that reports a wider bucket, such as
/// "one to five years", may put it in one year and leave the others `None`, so
/// a missing year is not a zero. The row field holding a schedule is `None`
/// when the source sends none of its parts.
pub struct MaturitySchedule {
    /// Due within one year.
    pub year_1: Option<Money>,
    /// Due in the second year.
    pub year_2: Option<Money>,
    /// Due in the third year.
    pub year_3: Option<Money>,
    /// Due in the fourth year.
    pub year_4: Option<Money>,
    /// Due in the fifth year.
    pub year_5: Option<Money>,
    /// Due after the fifth year.
    pub beyond: Option<Money>,
    /// The total the source reports, which is **not** necessarily the sum of
    /// the parts: the parts are the amounts payable, while the total is the
    /// balance sheet amount. For debt that is the carrying amount, net of
    /// discounts and issuance costs; for operating leases it is the lease
    /// liability, the present value of the payments.
    pub total: Option<Money>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
/// Cashflow statement row.
///
/// # Sign convention
///
/// Fields on this struct fall into three kinds, and the sign rule differs by
/// kind.
///
/// ## Direct cash flows
///
/// Fields that record cash actually moving - the section subtotals
/// [`Self::operating_cashflow`], [`Self::investing_cashflow`], and
/// [`Self::financing_cashflow`], the individual investing and financing lines
/// [`Self::capital_expenditures`], [`Self::purchase_of_business`],
/// [`Self::issuance_of_debt`], [`Self::repayment_of_debt`],
/// [`Self::repurchase_of_capital_stock`], and
/// [`Self::cash_dividends_paid`], the supplemental
/// [`Self::income_taxes_paid`], and the derived [`Self::free_cash_flow`] -
/// are signed from the perspective of the company's cash balance, matching how
/// the statement of cash flows is presented:
///
/// - **Cash inflows are positive.**
/// - **Cash outflows are negative.**
///
/// This applies to outflows that are conventionally quoted as positive
/// magnitudes elsewhere: [`Self::capital_expenditures`],
/// [`Self::purchase_of_business`], [`Self::repayment_of_debt`],
/// [`Self::repurchase_of_capital_stock`], and
/// [`Self::cash_dividends_paid`] are all negative for a company that spent
/// cash. Providers that publish these as unsigned magnitudes must negate them
/// before mapping into this struct.
///
/// To read them as positive payments, call the method that negates the field:
/// [`Self::capex()`], [`Self::acquisitions()`], [`Self::repurchases()`] and
/// [`Self::dividends_paid()`]. An unexpected inflow stays visible as a
/// negative payment. [`Self::investment_in_working_capital()`] does the same
/// for [`Self::change_in_working_capital`], positive when working capital grew.
///
/// ## Non-cash reconciliation adjustments
///
/// [`Self::depreciation_and_amortization`],
/// [`Self::stock_based_compensation`], and
/// [`Self::change_in_working_capital`] are **not** cash flows. They are
/// reconciling items *within* [`Self::operating_cashflow`], bridging
/// [`Self::net_income`] to it under the indirect method, and are already
/// included in that subtotal rather than adding to it.
///
/// Their sign is their effect on operating cash flow, not a direction of cash
/// movement: an item added back to net income is **positive**, an item
/// deducted is **negative**. So [`Self::depreciation_and_amortization`] and
/// [`Self::stock_based_compensation`] are positive - they are non-cash
/// expenses added back - even though no cash moved, and
/// [`Self::change_in_working_capital`] is negative when working capital grew
/// and consumed cash. Do not read a positive add-back as an inflow, and do not
/// sum these fields with the direct cash flows above; doing so double-counts
/// them.
///
/// [`Self::net_income`] is likewise not a cash flow: it is the starting point
/// of that reconciliation, signed as on the income statement and negative for
/// a loss-making period.
///
/// ## Balances
///
/// [`Self::end_cash_position`] is a point-in-time *balance*, neither a flow nor
/// an adjustment, and is positive for a company holding cash.
///
/// # Reported vs. derived fields
///
/// [`Self::free_cash_flow`] is a derived value carried as reported by the
/// source; `paft` never computes or reconciles it against
/// [`Self::operating_cashflow`] and [`Self::capital_expenditures`], and sources
/// disagree on what enters it.
pub struct CashflowRow {
    /// Financial period with structured variants and extensible fallback.
    #[cfg_attr(feature = "dataframe", df_derive(as_string))]
    pub period: ReportingPeriod,
    /// Operating cashflow.
    pub operating_cashflow: Option<Money>,
    /// Capital expenditures.
    ///
    /// Negative when cash was spent on capital assets, per the struct-level
    /// sign convention.
    pub capital_expenditures: Option<Money>,
    /// Cash paid to acquire businesses, net of the cash they held.
    ///
    /// **Negative** when cash was spent on acquisitions, per the struct-level
    /// sign convention, and zero for a period without any. Proceeds from
    /// selling businesses are not netted in.
    pub purchase_of_business: Option<Money>,
    /// Free cash flow.
    ///
    /// Derived value as reported; see the struct-level note on derived fields.
    pub free_cash_flow: Option<Money>,
    /// Net income, the starting point of the operating-cash-flow
    /// reconciliation rather than a cash flow itself; see the struct-level
    /// sign convention.
    pub net_income: Option<Money>,
    /// Depreciation and amortization added back to net income.
    ///
    /// A non-cash reconciliation adjustment within
    /// [`Self::operating_cashflow`], positive as an add-back; see the
    /// struct-level sign convention. Distinct from
    /// [`IncomeStatementRow::depreciation_and_amortization`], which is the
    /// expense as presented on the income statement.
    pub depreciation_and_amortization: Option<Money>,
    /// Stock-based compensation added back to net income.
    ///
    /// A non-cash reconciliation adjustment within
    /// [`Self::operating_cashflow`], positive as an add-back; see the
    /// struct-level sign convention.
    pub stock_based_compensation: Option<Money>,
    /// Change in working capital as an adjustment within operating cash flow.
    ///
    /// This is the cash-flow-statement adjustment line, **not** the
    /// balance-sheet delta of
    /// [`BalanceSheetRow::working_capital`] between two periods. The two carry
    /// opposite signs: an *increase* in working capital consumes cash and
    /// therefore appears here as a **negative** adjustment.
    pub change_in_working_capital: Option<Money>,
    /// Net cash flow from investing activities.
    ///
    /// Typically negative for a company investing more than it divests.
    pub investing_cashflow: Option<Money>,
    /// Net cash flow from financing activities.
    pub financing_cashflow: Option<Money>,
    /// Proceeds from issuance of debt.
    ///
    /// Positive when the company raised cash, per the struct-level sign
    /// convention.
    pub issuance_of_debt: Option<Money>,
    /// Repayment of debt.
    ///
    /// Negative when cash was spent repaying debt, per the struct-level sign
    /// convention.
    pub repayment_of_debt: Option<Money>,
    /// Repurchase of capital stock (buybacks).
    ///
    /// Negative when cash was spent on repurchases, per the struct-level sign
    /// convention.
    pub repurchase_of_capital_stock: Option<Money>,
    /// Cash dividends paid.
    ///
    /// Negative when cash was distributed to shareholders, per the
    /// struct-level sign convention.
    pub cash_dividends_paid: Option<Money>,
    /// Cash and cash equivalents at end of period.
    ///
    /// A point-in-time balance, not a flow: the struct-level sign convention
    /// does not apply, and this is positive for a company holding cash.
    pub end_cash_position: Option<Money>,
    /// Income taxes paid in cash, from the supplemental disclosures.
    ///
    /// **Negative** for tax paid and positive for a net refund, per the
    /// struct-level sign convention. Already included in
    /// [`Self::operating_cashflow`]; compare it with
    /// [`IncomeStatementRow::income_tax_expense`] to see booked tax against
    /// cash tax.
    pub income_taxes_paid: Option<Money>,
    /// A REIT's diluted adjusted funds from operations (AFFO), a non-GAAP total
    /// as the company reports it: AFFO available to common stockholders plus
    /// the AFFO allocable to dilutive non-controlling interests.
    ///
    /// A performance measure, not a cash flow: the struct-level sign
    /// convention does not apply, and it is negative only for a loss.
    pub diluted_adjusted_funds_from_operations: Option<Money>,
    /// A REIT's diluted AFFO per common share, as the company reports it,
    /// typed like [`IncomeStatementRow::diluted_eps`].
    pub diluted_adjusted_funds_from_operations_per_share: Option<Price>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
/// Corporate calendar entries (earnings/dividends).
pub struct Calendar {
    /// Upcoming or historical earnings dates.
    #[serde(with = "paft_core::serde_helpers::ts_milliseconds_vec")]
    pub earnings_dates: Vec<DateTime<Utc>>,
    /// Ex-dividend calendar date.
    #[serde(default)]
    pub ex_dividend_date: Option<NaiveDate>,
    /// Dividend payment calendar date.
    #[serde(default)]
    pub dividend_payment_date: Option<NaiveDate>,
}
