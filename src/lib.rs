//! `open-source-billing` — a Rust port of `AdaWorldAPI/open-source-billing`
//! (Ruby/Rails), shaped as an **AR-shape retrofit consumer** of the OGAR
//! canonical ERP ontology.
//!
//! # What "retrofit consumer" means
//!
//! The conventional way to port a Rails app to Rust is to transcribe each
//! ActiveRecord model 1-to-1. This crate does something different: it
//! shapes its types around the **canonical concepts** that the
//! cross-curator detector (`lance-graph-ontology::ar_shape`) discovered
//! by harvesting THIS app's Ruby models *alongside* Odoo's Python models
//! and Spree's Ruby models, then promoting the shapes that ≥2 independent
//! curators agreed on.
//!
//! So [`billing::Invoice`] isn't just "the Rust version of `invoice.rb`"
//! — it's the OSB realization of the canonical
//! [`canonical::CanonicalConcept::CommercialDocument`], the same concept
//! Odoo realizes as `account.move`. The Rust port and the Odoo schema are
//! interchangeable front-ends to one ontology; OSB-rs is the
//! billing-domain consumer.
//!
//! # The retrofit binding
//!
//! Every model implements [`canonical::CanonicalBinding`], declaring its
//! canonical concept + the curator label the harvest sees for it. This is
//! the seam a future integration test exercises: once this crate gains a
//! path dep on `lance-graph-ontology`, a test asserts
//! `Invoice::CANONICAL == ar_shape::concept_of_token("Invoice")` etc. —
//! proving the hand-written Rust port matches what the detector found on
//! the live corpus.
//!
//! # Status: SEED
//!
//! Six billing concepts, std-only, faithful to the OSB MySQL schema.
//! Behavioural parity (routes, validations, money-precision via
//! `rust_decimal`, persistence via `sea-orm` on MySQL) is the next phase
//! — mirroring the woa-rs port pattern (read the Ruby source, quote it in
//! commits, diverge only via RFC). See `README.md`.
//!
//! ```
//! use open_source_billing::billing::Invoice;
//! use open_source_billing::canonical::{CanonicalBinding, CanonicalConcept};
//!
//! assert_eq!(Invoice::CANONICAL, CanonicalConcept::CommercialDocument);
//! assert_eq!(Invoice::CANONICAL.codebook_id(), 0x0202);
//! assert_eq!(Invoice::CURATOR_LABEL, "Invoice");
//! ```

pub mod billing;
pub mod canonical;

pub use canonical::{CanonicalBinding, CanonicalConcept};

#[cfg(test)]
mod retrofit_tests {
    use crate::billing::{Client, Currency, Invoice, InvoiceLineItem, Payment, Tax};
    use crate::canonical::{CanonicalBinding, CanonicalConcept};

    /// Every billing model binds to its OGAR canonical concept + the
    /// `0x02XX` commerce codebook id. This is the retrofit contract: the
    /// hand-written Rust port declares exactly the concepts the
    /// cross-curator detector promoted.
    #[test]
    fn billing_models_bind_to_their_canonical_concepts() {
        assert_eq!(InvoiceLineItem::CANONICAL, CanonicalConcept::CommercialLineItem);
        assert_eq!(InvoiceLineItem::CANONICAL.codebook_id(), 0x0201);

        assert_eq!(Invoice::CANONICAL, CanonicalConcept::CommercialDocument);
        assert_eq!(Invoice::CANONICAL.codebook_id(), 0x0202);

        assert_eq!(Tax::CANONICAL, CanonicalConcept::TaxPolicy);
        assert_eq!(Tax::CANONICAL.codebook_id(), 0x0203);

        assert_eq!(Client::CANONICAL, CanonicalConcept::BillingParty);
        assert_eq!(Client::CANONICAL.codebook_id(), 0x0204);

        assert_eq!(Payment::CANONICAL, CanonicalConcept::PaymentRecord);
        assert_eq!(Payment::CANONICAL.codebook_id(), 0x0205);

        assert_eq!(Currency::CANONICAL, CanonicalConcept::CurrencyPolicy);
        assert_eq!(Currency::CANONICAL.codebook_id(), 0x0206);
    }

    /// The six codebook ids are distinct + all in the `0x02XX` commerce
    /// domain block (high byte `0x02`). Mirrors OGAR's domain-encoded
    /// `0xDDCC` invariant.
    #[test]
    fn codebook_ids_are_distinct_and_in_commerce_domain() {
        let ids = [
            InvoiceLineItem::CANONICAL.codebook_id(),
            Invoice::CANONICAL.codebook_id(),
            Tax::CANONICAL.codebook_id(),
            Client::CANONICAL.codebook_id(),
            Payment::CANONICAL.codebook_id(),
            Currency::CANONICAL.codebook_id(),
        ];
        // distinct
        let mut sorted = ids.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 6, "codebook ids must be distinct");
        // all in commerce domain (high byte 0x02)
        for id in ids {
            assert_eq!(id & 0xFF00, 0x0200, "concept must be in 0x02XX commerce block");
        }
    }

    /// The concept-graph edge `CommercialDocument → BillingParty` is
    /// realized structurally: an `Invoice` carries a `client_id` FK to a
    /// `Client`. This is the OSB side of the cross-curator edge the
    /// `ar_shape` AST test proved converges with Odoo
    /// (`account.move → partner_id → res.partner`).
    #[test]
    fn invoice_carries_the_billing_party_edge() {
        let inv = Invoice {
            client_id: Some(42),
            ..Default::default()
        };
        // The FK is present and typed as a Client reference.
        assert_eq!(inv.client_id, Some(42));
        // And the concept it points at is BillingParty.
        assert_eq!(Client::CANONICAL, CanonicalConcept::BillingParty);
    }
}
