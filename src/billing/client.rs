//! `Client` → OGAR `BillingParty` (`0x0204`).
//!
//! Source: `app/models/client.rb` + schema `create_table "clients"`.
//! Cross-curator twin: Odoo `res.partner` (the unified
//! customer/vendor/contact). The OSB `Client` is devise-backed (it can
//! log into the customer portal) — that auth surface is a leaf detail
//! the canonical `BillingParty` concept does not carry.

use crate::canonical::{CanonicalBinding, CanonicalConcept, Id, Timestamp};

/// A counterparty an invoice is issued to. `has_many :invoices,
/// :payments, :projects`; `belongs_to :currency`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Client {
    pub id: Id,
    /// Validated `presence: true` (org or person).
    pub organization_name: Option<String>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub home_phone: Option<String>,
    pub mobile_number: Option<String>,
    pub send_invoice_by: Option<String>,
    pub country: Option<String>,
    pub address_street1: Option<String>,
    pub address_street2: Option<String>,
    pub city: Option<String>,
    pub province_state: Option<String>,
    pub postal_zip_code: Option<String>,
    pub industry: Option<String>,
    pub company_size: Option<String>,
    pub business_phone: Option<String>,
    pub fax: Option<String>,
    pub internal_notes: Option<String>,
    /// FK → [`super::Currency`] (the `CurrencyPolicy` edge).
    pub currency_id: Id,
    pub archive_number: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl CanonicalBinding for Client {
    const CANONICAL: CanonicalConcept = CanonicalConcept::BillingParty;
    const CURATOR_LABEL: &'static str = "Client";
}
