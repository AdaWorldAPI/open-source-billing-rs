# open-source-billing-rs

A Rust port of [`AdaWorldAPI/open-source-billing`](https://github.com/AdaWorldAPI/open-source-billing)
(Ruby/Rails), shaped as an **AR-shape retrofit consumer** of the OGAR
canonical ERP ontology.

## What makes this different from a 1-to-1 port

The conventional Rails→Rust port transcribes each ActiveRecord model
verbatim. This crate shapes its types around the **canonical concepts**
the cross-curator detector (`lance-graph-ontology::ar_shape`) discovered
by harvesting OSB's Ruby models *alongside* Odoo's Python models and
Spree's Ruby models — then promoting only the shapes that **≥2 independent
curators agreed on** (the OGAR promotion rule).

So `billing::Invoice` is not merely "the Rust version of `invoice.rb`" —
it is the OSB realization of the canonical concept `CommercialDocument`,
the same concept Odoo realizes as `account.move`. The Rust port and the
Odoo schema are interchangeable front-ends to one ontology.

## The six billing concepts

| Rust type           | OGAR canonical concept | Codebook | OSB Ruby source            | Odoo twin           |
|---------------------|------------------------|----------|----------------------------|---------------------|
| `InvoiceLineItem`   | `CommercialLineItem`   | `0x0201` | `invoice_line_item.rb`     | `account.move.line` |
| `Invoice`           | `CommercialDocument`   | `0x0202` | `invoice.rb`               | `account.move`      |
| `Tax`               | `TaxPolicy`            | `0x0203` | `tax.rb`                   | `account.tax`       |
| `Client`            | `BillingParty`         | `0x0204` | `client.rb`                | `res.partner`       |
| `Payment`           | `PaymentRecord`        | `0x0205` | `payment.rb`               | `account.payment`   |
| `Currency`          | `CurrencyPolicy`       | `0x0206` | `currency.rb`              | `res.currency`      |

Codebook ids are the `0x02XX` commerce/ERP block of `AdaWorldAPI/OGAR`'s
domain-encoded `0xDDCC` registry (high byte = domain, low byte = slot).

## The retrofit binding

Every model implements `canonical::CanonicalBinding`, declaring:
- `CANONICAL` — the OGAR concept it realizes,
- `CURATOR_LABEL` — the Ruby class name the harvest sees (kept as *leaf
  detail* per the doctrine: "labels are leaf detail; the SHAPE is what
  overlaps").

This is the seam a future integration test exercises: once this crate
gains a path dep on `lance-graph-ontology`, a test asserts
`Invoice::CANONICAL == ar_shape::concept_of_token("Invoice")` — proving
the hand-written Rust port matches what the detector found on the live
corpus.

## The cross-curator AST this realizes

`lance-graph-ontology::ar_shape` proved (on real harvested corpora) that
OSB (Rails) and Odoo emit the **same canonical concept graph** despite
different class names, field names, and predicate vocabularies:

```
CommercialLineItem ──→ CommercialDocument      (OSB invoice_id; Odoo move_id)
        │
        └──→ TaxPolicy                          (OSB tax_1/tax_2; Odoo tax_ids)

CommercialDocument ──→ BillingParty             (OSB client_id; Odoo partner_id)
```

The FK fields in these structs ARE that graph. `Invoice.client_id`,
`InvoiceLineItem.invoice_id`, `InvoiceLineItem.tax_1`/`tax_2` realize the
edges the detector found.

## Status: SEED

Six billing concepts, **std-only** (no network, no heavy deps), faithful
to the OSB MySQL schema (`db/schema.rb`). Money is a minor-unit `i64`
newtype (no float drift); timestamps are ISO-8601 strings.

### Next phases (mirroring the woa-rs port pattern)

1. **Persistence** — `sea-orm` entities on MySQL (the same DB OSB runs),
   behind a feature flag. Read the Ruby source, quote it in commits,
   diverge only via RFC.
2. **Money precision** — `rust_decimal::Decimal` (woa-rs RFC-009 money
   pivot: storage f64, DTO Decimal).
3. **Behavioural parity** — route handlers + validations, with a parity
   test suite hitting both the Ruby and Rust versions on golden data.
4. **Ontology integration test** — path dep on `lance-graph-ontology`,
   assert the `CanonicalBinding` declarations match the live detector.

## License

GPL-3.0 (inherited from upstream open-source-billing).

🤖 Seeded with [Claude Code](https://claude.com/claude-code)
