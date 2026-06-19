//! `Payment` → OGAR `PaymentRecord` (`0x0205`).
//!
//! Source: `app/models/payment.rb` + schema `create_table "payments"`.
//! Cross-curator twin: Odoo `account.payment`, Spree `Spree::Payment`. A
//! 3-curator-confirmed concept. The concept-graph edges
//! `PaymentRecord → CommercialDocument` (`invoice_id`) and
//! `→ BillingParty` (`client_id`) both hold.

use crate::canonical::{CanonicalBinding, CanonicalConcept, Id, Money, Timestamp};

/// An amount-bearing payment event against an invoice, dated, with a
/// method and a counterparty. `payment_amount` uses `decimal(15,3)` —
/// higher scale than the line-item `decimal(10,2)` (OSB stores
/// fractional payments for multi-currency settlement).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Payment {
    pub id: Id,
    /// FK → [`super::Invoice`] (the `CommercialDocument` edge).
    pub invoice_id: Id,
    pub payment_amount: Money,
    pub payment_type: Option<String>,
    pub payment_method: Option<String>,
    pub payment_date: Option<Timestamp>,
    pub notes: Option<String>,
    pub send_payment_notification: bool,
    pub paid_full: bool,
    pub credit_applied: Money,
    /// FK → [`super::Client`] (the `BillingParty` edge).
    pub client_id: Id,
    pub company_id: Id,
    pub status: Option<String>,
    /// FK → [`super::Currency`] (the `CurrencyPolicy` edge).
    pub currency_id: Id,
    pub archive_number: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl CanonicalBinding for Payment {
    const CANONICAL: CanonicalConcept = CanonicalConcept::PaymentRecord;
    const CURATOR_LABEL: &'static str = "Payment";
}
