use crate::{dom::*, restock};
use wasm_bindgen::prelude::*;

fn render() {
    let [daily, lead, safe, stock, batch, cover] =
        ["daily", "lead", "safe", "stock", "moq", "cover"].map(|id| num(id).max(0.));
    let plan = restock(daily, lead, safe, stock, batch, cover);
    let (rop, order) = (plan.reorder_at, plan.order);
    text("rop", format!("{rop} cái"));
    text("ss", format!("{} cái", plan.safety));
    text("order", format!("{order} cái"));
    let [stock, cover, safe] = [stock, cover, safe].map(|x| (x * 10.).round() / 10.);
    let message = if plan.urgent {
        format!(
            "🔔 Tồn hiện tại ({stock}) đã chạm hoặc dưới điểm đặt hàng lại ({rop}). Nên nhập thêm {order} cái ngay để đủ bán {cover} ngày (kể cả {safe} ngày dự phòng)."
        )
    } else {
        format!(
            "✅ Tồn hiện tại ({stock}) còn trên điểm đặt hàng lại ({rop}). Chưa cần nhập vội, nhưng nhớ theo dõi khi gần chạm mốc."
        )
    };
    text("verdict", message);
}

#[wasm_bindgen(start)]
pub fn start() {
    on("app", "input", |_| render());
    render();
}
