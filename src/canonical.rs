//! Canonical concept binding — the AR-shape retrofit anchor.
//!
//! Every billing domain type in this crate declares the **OGAR canonical
//! concept** it realizes, plus the **codebook id** that concept holds in
//! `AdaWorldAPI/OGAR`'s `const CODEBOOK`. This is what makes
//! `open-source-billing-rs` a *retrofit consumer* of the OGAR ontology
//! rather than a from-scratch port: the Rust types are shaped to match
//! the canonical concepts the cross-curator detector
//! (`lance-graph-ontology::ar_shape`) found by harvesting THIS app's
//! Ruby models alongside Odoo's.
//!
//! ## Provenance
//!
//! The canonical concepts + codebook ids are authoritative in two places:
//! - **Detection side:** `lance-graph-ontology::ar_shape::CanonicalConcept`
//!   — the cross-curator overlap detector that surfaced these concepts
//!   from the OSB + Odoo + Spree harvests (≥2-curator promotion rule).
//! - **Canonical-class side:** `AdaWorldAPI/OGAR`'s `const CODEBOOK` —
//!   the `0xDDCC` domain-encoded registry (high byte = domain, low byte
//!   = slot). Commerce/ERP is the `0x02XX` block.
//!
//! This enum MIRRORS that surface so the seed stays std-only (no heavy
//! dep on lance-graph-ontology). A future integration test — when this
//! crate gains a path dep on the ontology — asserts the mirror matches.

/// The OGAR canonical concept a billing type realizes. Commerce/ERP
/// domain (`0x02XX` in OGAR's domain-encoded codebook).
///
/// Mirror of `lance_graph_ontology::ar_shape::CanonicalConcept`, scoped
/// to the six billing-domain concepts OSB instantiates. The five
/// commerce concepts (SalesOrder, SalesOrderLine, FulfillmentFlow,
/// InventoryMovement, ProductOffering) live in the commerce port
/// (Spree-rs), not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CanonicalConcept {
    /// A per-line entry on a commercial document. `OSB::InvoiceLineItem`.
    CommercialLineItem,
    /// The parent commercial document (invoice / journal). `OSB::Invoice`.
    CommercialDocument,
    /// A named, rate-bearing tax binding. `OSB::Tax`.
    TaxPolicy,
    /// A counterparty (customer / supplier). `OSB::Client`.
    BillingParty,
    /// An amount-bearing payment event. `OSB::Payment`.
    PaymentRecord,
    /// A named currency carrying a code + label. `OSB::Currency`.
    CurrencyPolicy,
}

impl CanonicalConcept {
    /// The `u16` codebook id this concept holds in `AdaWorldAPI/OGAR`'s
    /// domain-encoded `const CODEBOOK` (`0x02XX` commerce/ERP block, per
    /// OGAR PR #66's renumber).
    #[must_use]
    pub const fn codebook_id(self) -> u16 {
        match self {
            Self::CommercialLineItem => 0x0201,
            Self::CommercialDocument => 0x0202,
            Self::TaxPolicy => 0x0203,
            Self::BillingParty => 0x0204,
            Self::PaymentRecord => 0x0205,
            Self::CurrencyPolicy => 0x0206,
        }
    }

    /// The stable snake_case canonical name (matches the OGAR resolver
    /// arms + the `ar_shape` concept token).
    #[must_use]
    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::CommercialLineItem => "commercial_line_item",
            Self::CommercialDocument => "commercial_document",
            Self::TaxPolicy => "tax_policy",
            Self::BillingParty => "billing_party",
            Self::PaymentRecord => "payment_record",
            Self::CurrencyPolicy => "currency_policy",
        }
    }
}

/// A billing domain type that retrofits onto an OGAR canonical concept.
/// Implemented by every model in [`crate::billing`]; the binding is what
/// lets a future `lance-graph-ontology` integration test verify the
/// Rust port matches the cross-curator detector's findings.
pub trait CanonicalBinding {
    /// The OGAR canonical concept this type realizes.
    const CANONICAL: CanonicalConcept;

    /// The curator label the harvest sees for this type (the Ruby class
    /// name, kept as leaf detail per the doctrine §2 correction:
    /// "labels are leaf detail; the SHAPE is what overlaps").
    const CURATOR_LABEL: &'static str;
}

// ─── std-only value types (migrate later, see Cargo.toml) ──────────────

/// Money as a minor-unit (cents) `i64` — no float drift. The OSB MySQL
/// schema stores `decimal(10,2)` / `decimal(15,3)`; this seed keeps the
/// integer minor unit. Migration target: `rust_decimal::Decimal`
/// (woa-rs RFC-009 money pivot), behind a `decimal` feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money {
    /// Amount in the currency's minor unit (e.g. cents).
    pub minor: i64,
}

impl Money {
    /// Construct from a minor-unit amount.
    #[must_use]
    pub const fn from_minor(minor: i64) -> Self {
        Self { minor }
    }
}

/// An ISO-8601 timestamp string. Migration target: `chrono::NaiveDateTime`
/// / `web_time` for WASM-safety, behind a `chrono` feature.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Timestamp(pub String);

/// A database row id (MySQL `integer` primary key). `None` before insert.
pub type Id = Option<i64>;
