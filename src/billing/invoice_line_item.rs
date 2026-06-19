//! `InvoiceLineItem` → OGAR `CommercialLineItem` (`0x0201`).
//!
//! Source: `app/models/invoice_line_item.rb` + schema
//! `create_table "invoice_line_items"`. Cross-curator twin: Odoo
//! `account.move.line`. The headline `lance-graph-ontology::ar_shape`
//! finding: this type's concept-graph edges
//! (`CommercialLineItem → CommercialDocument` via `invoice_id`;
//! `→ TaxPolicy` via `tax_1`/`tax_2`) converge with Odoo's
//! (`move_id → account.move`; `tax_ids → account.tax`) despite OSB using
//! TWO named FKs where Odoo uses ONE M2M.

use crate::canonical::{CanonicalBinding, CanonicalConcept, Id, Money, Timestamp};

/// One line on an invoice: quantity × unit_cost, with up to two tax
/// bindings, a parent-document FK, and an optional catalog item.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InvoiceLineItem {
    pub id: Id,
    /// FK → [`super::Invoice`] (the `CommercialDocument` parent edge).
    pub invoice_id: Id,
    /// FK → catalog item (the `ProductOffering` edge; OSB calls it `item`).
    pub item_id: Id,
    pub item_name: Option<String>,
    pub item_description: Option<String>,
    pub item_unit_cost: Money,
    pub item_quantity: Money,
    /// First tax FK → [`super::Tax`] (`TaxPolicy` edge #1).
    pub tax_1: Id,
    /// Second tax FK → [`super::Tax`] (`TaxPolicy` edge #2). The two
    /// named FKs collapse to Odoo's single `tax_ids` M2M — same
    /// canonical edge, different cardinality (the leaf-detail divergence
    /// the AST test tolerates).
    pub tax_2: Id,
    pub archive_number: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub actual_price: Money,
    /// FK → estimate (when the line originated on a quote, not an
    /// invoice). Resolves to `None` concept today (estimates not yet
    /// promoted — `concept_of_token("estimate") == None`, honestly).
    pub estimate_id: Id,
}

impl CanonicalBinding for InvoiceLineItem {
    const CANONICAL: CanonicalConcept = CanonicalConcept::CommercialLineItem;
    const CURATOR_LABEL: &'static str = "InvoiceLineItem";
}
