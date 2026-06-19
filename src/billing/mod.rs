//! Billing domain models — the six OGAR commerce/ERP canonical concepts
//! OSB instantiates, each shaped from the Ruby model + MySQL schema and
//! bound to its [`crate::canonical::CanonicalConcept`].
//!
//! | Rust type           | Canonical concept     | OGAR id  | Odoo twin          |
//! |---------------------|-----------------------|----------|--------------------|
//! | [`InvoiceLineItem`] | `CommercialLineItem`  | `0x0201` | `account.move.line`|
//! | [`Invoice`]         | `CommercialDocument`  | `0x0202` | `account.move`     |
//! | [`Tax`]             | `TaxPolicy`           | `0x0203` | `account.tax`      |
//! | [`Client`]          | `BillingParty`        | `0x0204` | `res.partner`      |
//! | [`Payment`]         | `PaymentRecord`       | `0x0205` | `account.payment`  |
//! | [`Currency`]        | `CurrencyPolicy`      | `0x0206` | `res.currency`     |

pub mod client;
pub mod currency;
pub mod invoice;
pub mod invoice_line_item;
pub mod payment;
pub mod tax;

pub use client::Client;
pub use currency::Currency;
pub use invoice::Invoice;
pub use invoice_line_item::InvoiceLineItem;
pub use payment::Payment;
pub use tax::Tax;
