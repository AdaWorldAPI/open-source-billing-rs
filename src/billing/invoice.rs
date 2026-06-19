//! `Invoice` → OGAR `CommercialDocument` (`0x0202`).
//!
//! Source: `AdaWorldAPI/open-source-billing@61cd6ed`
//! `app/models/invoice.rb` + `db/schema.rb` `create_table "invoices"`.
//! Cross-curator twin: Odoo `account.move`. The shared concept-graph
//! edge `CommercialDocument → BillingParty` (here: `client_id`) is what
//! `lance-graph-ontology::ar_shape` proved converges across OSB + Odoo.

use crate::canonical::{CanonicalBinding, CanonicalConcept, Id, Money, Timestamp};

/// A customer-facing invoice — the parent commercial document of its
/// line items, counterparty-bound (`client_id` → `BillingParty`),
/// currency-bound, and state-machined (`status`: draft → sent → paid).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Invoice {
    pub id: Id,
    /// Gapless human-facing number (OSB `invoice_number`).
    pub invoice_number: Option<String>,
    pub invoice_date: Option<Timestamp>,
    pub po_number: Option<String>,
    pub discount_percentage: Money,
    /// FK → [`crate::billing::Client`] (the `BillingParty` edge).
    pub client_id: Id,
    pub terms: Option<String>,
    pub notes: Option<String>,
    /// Lifecycle state (`draft` / `sent` / `paid` / `partial` / …).
    pub status: Option<String>,
    pub sub_total: Money,
    pub discount_amount: Money,
    pub tax_amount: Money,
    pub invoice_total: Money,
    /// soft-delete / archival (`acts_as_archival` + `acts_as_paranoid`).
    pub archive_number: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub payment_terms_id: Id,
    pub due_date: Option<Timestamp>,
    pub discount_type: Option<String>,
    pub company_id: Id,
    pub project_id: Id,
    /// `invoice` / `recurring` / `credit_note` (the doc-type persona).
    pub invoice_type: Option<String>,
    /// FK → [`crate::billing::Currency`] (the `CurrencyPolicy` edge).
    pub currency_id: Id,
    /// FK → [`crate::billing::Tax`] (the document-level `TaxPolicy` edge).
    pub tax_id: Id,
}

impl CanonicalBinding for Invoice {
    const CANONICAL: CanonicalConcept = CanonicalConcept::CommercialDocument;
    const CURATOR_LABEL: &'static str = "Invoice";
}
