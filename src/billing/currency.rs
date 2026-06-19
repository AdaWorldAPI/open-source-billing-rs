//! `Currency` → OGAR `CurrencyPolicy` (`0x0206`).
//!
//! Source: `app/models/currency.rb` + schema `create_table "currencies"`.
//! Cross-curator twin: Odoo `res.currency`. The Ruby model validates
//! `code`, `title`, `unit` presence — the three load-bearing fields.

use crate::canonical::{CanonicalBinding, CanonicalConcept, Id, Timestamp};

/// A named currency: `code` (ISO 4217, e.g. "USD"), `title` (display
/// name), `unit` (symbol, e.g. "$"). `has_many :invoices`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Currency {
    pub id: Id,
    /// Display name (e.g. "US Dollar"). Validated `presence: true`.
    pub title: Option<String>,
    /// ISO 4217 code (e.g. "USD"). Validated `presence: true`.
    pub code: Option<String>,
    /// Symbol (e.g. "$"). Validated `presence: true`.
    pub unit: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl CanonicalBinding for Currency {
    const CANONICAL: CanonicalConcept = CanonicalConcept::CurrencyPolicy;
    const CURATOR_LABEL: &'static str = "Currency";
}
