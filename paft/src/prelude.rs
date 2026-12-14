//! Commonly used types for convenient glob import.
//!
//! Note: All enums expose a canonical `code()` string used by both `Display`
//! and serde to ensure round-trip stability across providers.

// Re-export core types via namespaced modules
#[cfg(feature = "domain")]
pub use crate::domain::{
    AssetKind, CalendarPeriod, Canonical, Exchange, Figi, FiscalPeriod, Horizon, Instrument, Isin,
    MarketState, OtherAssetKind, OtherExchange, OtherHorizon, OtherMarketState, OtherPeriod,
    PeriodDate, PeriodYear, QuarterOfYear, ReportingPeriod, StringCode, Symbol, canonicalize,
};
pub use crate::money::{
    Currency, IsoCurrency, Money, OtherCurrency, Price, PriceAmount, QuantityAmount,
};
pub use crate::{
    Decimal, DecimalConstraintError, Error, Fraction, MAX_CANONICAL_TOKEN_LEN, NonNegativeDecimal,
    PositiveDecimal, Result, RoundingStrategy,
};

// Re-export dataframe traits
#[cfg(feature = "dataframe")]
pub use paft_utils::dataframe::{Decimal128Encode, ToDataFrame, ToDataFrameVec};

// Re-export fundamentals types (flattened via namespace)
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::FundamentalsError;
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::analysis::{
    AnalysisSummary, Earnings, EarningsEstimate, EarningsQuarter, EarningsQuarterEps,
    EarningsTrendRow, EarningsYear, EpsRevisions, EpsTrend, OtherRecommendationAction,
    OtherRecommendationGrade, PriceTarget, RecommendationAction, RecommendationGrade,
    RecommendationRow, RecommendationSummary, RevenueEstimate, RevisionPoint, TrendPoint,
    UpgradeDowngradeRow,
};
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::esg::{EsgInvolvement, EsgScores, EsgSummary};
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::holders::{
    InsiderPosition, InsiderRosterHolder, InsiderTransaction, InstitutionalHolder, MajorHolder,
    NetSharePurchaseActivity, OtherInsiderPosition, OtherTransactionType, TransactionType,
};
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::profile::{
    Address, CompanyProfile, FundKind, FundProfile, OtherFundKind, Profile, ShareCount,
};
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::statements::{
    BalanceSheetRow, Calendar, CashflowRow, IncomeStatementRow, MaturitySchedule,
};
#[cfg(feature = "fundamentals")]
pub use crate::fundamentals::statistics::KeyStatistics;

// Re-export market types (flattened via namespace)
#[cfg(feature = "market")]
pub use crate::market::{
    Action, AdjustmentAnchor, AdjustmentMethod, BookLevel, Candle, CandleUpdate,
    CorporateActionAdjustmentCause, CorporateActionAdjustmentCauses, DownloadEntry,
    DownloadResponse, GenericBookLevel, GenericCandle, GenericCandleUpdate, GenericDownloadEntry,
    GenericDownloadResponse, GenericHistoryResponse, GenericNewsArticle, GenericOptionChain,
    GenericOptionContract, GenericOptionUpdate, GenericOrderBook, GenericQuote, GenericQuoteUpdate,
    GenericSearchResponse, GenericSearchResult, HistoryFlags, HistoryMeta, HistoryRequest,
    HistoryRequestBuilder, HistoryResponse, HistoryValidationError, Interval, NewsArticle,
    NewsRequest, NewsTab, Ohlc, OhlcPriceBasis, OptionChain, OptionChainRequest, OptionContract,
    OptionContractKey, OptionExpirationsRequest, OptionExpirationsResponse, OptionGreeks,
    OptionSide, OptionUpdate, OrderBook, PriceBasis, Quote, QuoteUpdate, Range, SearchRequest,
    SearchRequestBuilder, SearchResponse, SearchResult, TimeSpec,
};

// Re-export aggregates snapshot types
#[cfg(feature = "aggregates")]
pub use crate::aggregates::{GenericSnapshot, Snapshot};

#[cfg(feature = "prediction")]
pub use crate::prediction::{
    BinaryMarket, BinaryMarketKey, BinaryOrderBook, BinaryOrderDirection, BinaryOutcome,
    BinaryOutcomeInstruments, BinaryPayoutVector, BinaryQuote, BinarySettlement, BookSide,
    ClaimDescriptor, ContractQuantity, EventStructure, NonZeroContractQuantity,
    NonZeroOutcomePayout, OutcomeInstrument, OutcomeOrderBook, OutcomePayout, OutcomePrice,
    PredictionBookLevel, PredictionError, PredictionEvent, PredictionEventId, PredictionEventKey,
    PredictionMarket, PredictionMarketId, PredictionMarketKey, PredictionMarketStatus,
    PredictionOutcomeId, PredictionQuoteLevel, PredictionSeriesId, PredictionSeriesKey,
    PredictionTrade, PredictionVenue, PriceGrid, PriceTick, TradeAction,
};
