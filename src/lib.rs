#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

#[derive(Debug, PartialEq)]
pub struct Restock {
    pub safety: f64,
    pub reorder_at: f64,
    pub order: f64,
    pub urgent: bool,
}

/// Round the reserve up before including it in lead time demand and target stock.
pub fn restock(daily: f64, lead: f64, safe: f64, stock: f64, batch: f64, cover: f64) -> Restock {
    let daily = daily.max(0.0);
    let stock = stock.max(0.0);
    let batch = batch.max(1.0);
    let safety = (daily * safe.max(0.0)).ceil();
    let reorder_at = (daily * lead.max(0.0) + safety).ceil();
    let target = (daily * cover.max(0.0) + safety).ceil();
    let need = (target - stock).max(0.0);
    Restock {
        safety,
        reorder_at,
        order: (need / batch).ceil() * batch,
        urgent: stock <= reorder_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_is_inclusive_and_order_uses_whole_batches() {
        assert_eq!(
            restock(10., 7., 3., 100., 12., 14.),
            Restock {
                safety: 30.,
                reorder_at: 100.,
                order: 72.,
                urgent: true
            }
        );
    }

    #[test]
    fn fractional_demand_rounds_safety_first() {
        assert_eq!(
            restock(1.5, 1.5, 0.5, 5., 0., 6.),
            Restock {
                safety: 1.,
                reorder_at: 4.,
                order: 5.,
                urgent: false
            }
        );
    }

    #[test]
    fn excess_stock_or_negative_sales_do_not_create_orders() {
        assert_eq!(restock(2., 7., 3., 50., 10., 14.).order, 0.);
        assert_eq!(restock(-2., 7., 3., -1., -4., 14.).order, 0.);
    }
}
