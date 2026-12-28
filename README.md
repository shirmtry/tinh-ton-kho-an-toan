# 📈 Tính Tồn Kho An Toàn & Điểm Đặt Hàng
**Bán đều mỗi ngày nhưng không biết khi nào nên nhập thêm? Tool tính hộ điểm đặt hàng để không bị đứt hàng.**

_Tính điểm đặt hàng lại và tồn kho an toàn cho shop nhỏ._

![Vite](https://img.shields.io/badge/Vite-6.x-646CFF?style=for-the-badge&logo=vite&logoColor=white)
![Vanilla JS](https://img.shields.io/badge/Vanilla%20JS-ES2022-F7DF1E?style=for-the-badge&logo=javascript&logoColor=black)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Đặt hàng quá muộn thì **đứt hàng mất khách**, đặt quá sớm thì **đọng vốn**. Điểm đặt hàng lại (ROP) là con số giúp bạn nhập hàng đúng lúc.

Chỉ cần biết mỗi ngày bán trung bình bao nhiêu và hàng về mất mấy ngày.

## ✨ Tính năng nổi bật

* 📦 **Tính điểm đặt hàng lại**: ROP = nhu cầu mỗi ngày × thời gian chờ hàng + tồn kho an toàn.
* 🛡️ **Tồn kho an toàn**: Tính theo số ngày dự phòng bạn chọn để phòng lúc bán chạy hơn.
* 🔔 **Gợi ý hành động**: So với tồn hiện tại để báo có cần nhập thêm ngay không.
* 🧮 **Gợi ý lượng nhập**: Đề xuất nhập thêm bao nhiêu để về mức tồn an toàn.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

```shell
git clone https://github.com/shirmtry/tinh-ton-kho-an-toan.git
cd tinh-ton-kho-an-toan
npm install
npm run dev
```

Build bản production:

```shell
npm run build
npm run preview
```

## 🎮 Cách dùng

1. Nhập số lượng bán trung bình mỗi ngày.
2. Nhập thời gian chờ hàng về (ngày) và số ngày dự phòng.
3. Nhập tồn kho hiện tại và lượng nhập tối thiểu của nhà cung cấp (nếu có).
4. Xem điểm đặt hàng lại và nên nhập thêm bao nhiêu.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Vite · **Tính Tồn Kho An Toàn & Điểm Đặt Hàng**
