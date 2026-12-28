const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const ids = ['daily', 'lead', 'safe', 'stock', 'moq', 'cover'];
function calc() {
  const v = {};
  ids.forEach((id) => { v[id] = Math.max(0, Number($('#' + id).value) || 0); });
  const moq = Math.max(1, v.moq);
  const ss = Math.ceil(v.daily * v.safe);
  const rop = Math.ceil(v.daily * v.lead + ss);
  const target = Math.ceil(v.daily * v.cover + ss);
  let need = Math.max(0, target - v.stock);
  let order = need > 0 ? Math.ceil(need / moq) * moq : 0;
  $('#rop').textContent = rop + ' cái';
  $('#ss').textContent = ss + ' cái';
  $('#order').textContent = order + ' cái';
  $('#verdict').textContent = v.stock <= rop
    ? '🔔 Tồn hiện tại (' + floor(v.stock) + ') đã chạm hoặc dưới điểm đặt hàng lại (' + rop + '). Nên nhập thêm ' + order + ' cái ngay để đủ bán ' + floor(v.cover) + ' ngày (kể cả ' + floor(v.safe) + ' ngày dự phòng).'
    : '✅ Tồn hiện tại (' + floor(v.stock) + ') còn trên điểm đặt hàng lại (' + rop + '). Chưa cần nhập vội, nhưng nhớ theo dõi khi gần chạm mốc.';
}
function floor(n) { return Math.round(n * 10) / 10; }
ids.forEach((id) => $('#' + id).addEventListener('input', calc));
calc();
