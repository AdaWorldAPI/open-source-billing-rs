//! `Tax` → OGAR `TaxPolicy` (`0x0203`).
//!
//! Source: `app/models/tax.rb` + schema `create_table "taxes"`.
//! Cross-curator twin: Odoo `account.tax`, Spree `Spree::TaxRate`. A
//! 3-curator-confirmed concept (`ar_shape` SMOKE-4 + Spree SMOKE-5).

use crate::canonical::{CanonicalBinding, CanonicalConcept, Id, Money, Timestamp};

/// A named, rate-bearing tax. `percentage` is the rate; consumed by
/// [`super::InvoiceLineItem`]'s `tax_1`/`tax_2` and [`super::Invoice`]'s
/// `tax_id`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tax {
    pub id: Id,
    /// Validated `presence: true` in the Ruby model.
    pub name: Option<String>,
    /// Rate as a percentage (`decimal(10,2)`). Validated `presence: true`.
    pub percentage: Money,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub archive_number: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
}

impl CanonicalBinding for Tax {
    const CANONICAL: CanonicalConcept = CanonicalConcept::TaxPolicy;
    const CURATOR_LABEL: &'static str = "Tax";
}
