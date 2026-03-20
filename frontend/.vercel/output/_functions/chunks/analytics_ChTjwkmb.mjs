import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';

var __freeze = Object.freeze;
var __defProp = Object.defineProperty;
var __template = (cooked, raw) => __freeze(__defProp(cooked, "raw", { value: __freeze(cooked.slice()) }));
var _a;
const $$Analytics = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Analytics;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "Analytics", "description": "Cookieless traffic overview.", "user": user }, { "default": async ($$result2) => renderTemplate(_a || (_a = __template(["  ", `<div style="display: flex; gap: 0.5rem; margin-bottom: 1.5rem;"> <button class="btn-secondary period-btn active" data-days="7" style="min-height: auto; padding: 0.375rem 0.75rem; font-size: 0.75rem;">7 days</button> <button class="btn-secondary period-btn" data-days="30" style="min-height: auto; padding: 0.375rem 0.75rem; font-size: 0.75rem;">30 days</button> <button class="btn-secondary period-btn" data-days="90" style="min-height: auto; padding: 0.375rem 0.75rem; font-size: 0.75rem;">90 days</button> </div>  <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 1rem; margin-bottom: 1.5rem;"> <div class="card"> <div class="card-label">Total Views</div> <div class="card-value" id="stat-views">—</div> </div> <div class="card"> <div class="card-label">Unique Visitors</div> <div class="card-value" id="stat-uniques">—</div> </div> <div class="card"> <div class="card-label">Avg. Read Time</div> <div class="card-value" id="stat-readtime">—</div> </div> </div>  <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; margin-bottom: 1.5rem;"> <!-- Daily visitors chart --> <div class="card" style="padding: 1rem;"> <h3 style="font-size: 0.875rem; font-weight: 600; margin-bottom: 0.75rem;">Daily Visitors</h3> <canvas id="chart-daily" height="200" style="width: 100%;"></canvas> </div> <!-- Geographic distribution --> <div class="card" style="padding: 1rem;"> <h3 style="font-size: 0.875rem; font-weight: 600; margin-bottom: 0.75rem;">Geographic Distribution</h3> <div id="geo-list" style="font-size: 0.8125rem;"></div> </div> </div>  <div class="card" style="padding: 0;"> <div style="padding: 1rem 1.5rem; border-bottom: 1px solid var(--color-border);"> <h3 style="font-size: 0.875rem; font-weight: 600;">Top Pages</h3> </div> <table class="data-table" id="pages-table"> <thead> <tr> <th>Page</th> <th style="text-align: right;">Views</th> <th style="text-align: right;">Avg. Read Time</th> </tr> </thead> <tbody id="pages-body"> <tr><td colspan="3" style="text-align: center; color: var(--color-muted-foreground); padding: 2rem;">Loading...</td></tr> </tbody> </table> </div> <script>
    let currentDays = 7;

    async function loadAnalytics(days) {
      currentDays = days;

      // Active button
      document.querySelectorAll(".period-btn").forEach(function(btn) {
        btn.classList.toggle("active", btn.dataset.days == days);
        btn.style.background = btn.dataset.days == days ? "var(--color-primary)" : "";
        btn.style.color = btn.dataset.days == days ? "var(--color-primary-foreground)" : "";
      });

      try {
        var res = await fetch("/api/analytics?days=" + days, { credentials: "include" });
        var data = await res.json();
        if (data.error) throw new Error(data.error);

        // Summary
        document.getElementById("stat-views").textContent = data.summary.totalViews.toLocaleString();
        document.getElementById("stat-uniques").textContent = data.summary.uniqueVisitors.toLocaleString();
        var rt = data.summary.avgReadTime;
        document.getElementById("stat-readtime").textContent = rt > 60 ? Math.round(rt / 60) + "m" : Math.round(rt) + "s";

        // Daily chart
        drawChart(data.daily);

        // Geo
        drawGeo(data.countries);

        // Top pages
        drawPages(data.topPages);
      } catch (err) {
        document.getElementById("stat-views").textContent = "—";
        document.getElementById("stat-uniques").textContent = "—";
        document.getElementById("stat-readtime").textContent = "—";
      }
    }

    function drawChart(daily) {
      var canvas = document.getElementById("chart-daily");
      var ctx = canvas.getContext("2d");
      var dpr = window.devicePixelRatio || 1;
      var rect = canvas.getBoundingClientRect();
      canvas.width = rect.width * dpr;
      canvas.height = 200 * dpr;
      ctx.scale(dpr, dpr);
      var W = rect.width;
      var H = 200;
      ctx.clearRect(0, 0, W, H);

      if (!daily.length) {
        ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--muted-foreground") || "#888";
        ctx.font = "13px sans-serif";
        ctx.textAlign = "center";
        ctx.fillText("No data yet", W / 2, H / 2);
        return;
      }

      var maxViews = Math.max(1, Math.max.apply(null, daily.map(function(d) { return d.views; })));
      var maxUniq = Math.max(1, Math.max.apply(null, daily.map(function(d) { return d.uniqueVisitors; })));
      var maxVal = Math.max(maxViews, maxUniq);
      var pad = { top: 10, right: 10, bottom: 30, left: 40 };
      var cW = W - pad.left - pad.right;
      var cH = H - pad.top - pad.bottom;
      var barW = Math.max(2, (cW / daily.length) - 2);

      // Grid lines
      ctx.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue("--border") || "#e5e5e5";
      ctx.lineWidth = 0.5;
      for (var i = 0; i <= 4; i++) {
        var y = pad.top + (cH / 4) * i;
        ctx.beginPath(); ctx.moveTo(pad.left, y); ctx.lineTo(W - pad.right, y); ctx.stroke();
      }

      // Bars (views)
      var isDark = document.documentElement.classList.contains("dark");
      ctx.fillStyle = isDark ? "rgba(255,107,1,0.3)" : "rgba(0,108,172,0.2)";
      daily.forEach(function(d, i) {
        var x = pad.left + (cW / daily.length) * i + 1;
        var h = (d.views / maxVal) * cH;
        ctx.fillRect(x, pad.top + cH - h, barW, h);
      });

      // Line (unique visitors)
      ctx.strokeStyle = isDark ? "#ff6b01" : "#006cac";
      ctx.lineWidth = 2;
      ctx.beginPath();
      daily.forEach(function(d, i) {
        var x = pad.left + (cW / daily.length) * i + barW / 2;
        var y = pad.top + cH - (d.uniqueVisitors / maxVal) * cH;
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      });
      ctx.stroke();

      // Dots
      ctx.fillStyle = isDark ? "#ff6b01" : "#006cac";
      daily.forEach(function(d, i) {
        var x = pad.left + (cW / daily.length) * i + barW / 2;
        var y = pad.top + cH - (d.uniqueVisitors / maxVal) * cH;
        ctx.beginPath(); ctx.arc(x, y, 3, 0, Math.PI * 2); ctx.fill();
      });

      // X labels (every Nth date)
      ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--muted-foreground") || "#888";
      ctx.font = "10px sans-serif";
      ctx.textAlign = "center";
      var step = Math.max(1, Math.floor(daily.length / 7));
      daily.forEach(function(d, i) {
        if (i % step === 0) {
          var x = pad.left + (cW / daily.length) * i + barW / 2;
          var parts = d.date.split("-");
          ctx.fillText(parts[1] + "/" + parts[2], x, H - 8);
        }
      });

      // Y labels
      ctx.textAlign = "right";
      for (var i = 0; i <= 4; i++) {
        var val = Math.round((maxVal / 4) * (4 - i));
        var y = pad.top + (cH / 4) * i + 4;
        ctx.fillText(val.toString(), pad.left - 6, y);
      }

      // Legend
      ctx.font = "11px sans-serif";
      ctx.textAlign = "left";
      ctx.fillStyle = isDark ? "rgba(255,107,1,0.5)" : "rgba(0,108,172,0.4)";
      ctx.fillRect(pad.left, H - 16, 10, 10);
      ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--foreground") || "#333";
      ctx.fillText("Views", pad.left + 14, H - 7);
      ctx.fillStyle = isDark ? "#ff6b01" : "#006cac";
      ctx.beginPath(); ctx.arc(pad.left + 80, H - 11, 4, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--foreground") || "#333";
      ctx.fillText("Unique", pad.left + 88, H - 7);
    }

    function drawGeo(countries) {
      var el = document.getElementById("geo-list");
      if (!countries.length) {
        el.innerHTML = '<p style="color:var(--color-muted-foreground);padding:1rem;">No geographic data yet.</p>';
        return;
      }
      var max = countries[0].views;
      el.innerHTML = countries.map(function(c) {
        var pct = Math.round((c.views / max) * 100);
        return '<div style="display:flex;align-items:center;gap:0.5rem;margin-bottom:0.5rem;">' +
          '<span style="width:2rem;font-weight:500;">' + c.country + '</span>' +
          '<div style="flex:1;height:1.25rem;background:var(--color-muted);border-radius:var(--radius);overflow:hidden;">' +
            '<div style="height:100%;width:' + pct + '%;background:var(--color-primary);border-radius:var(--radius);transition:width 0.3s;"></div>' +
          '</div>' +
          '<span style="width:3rem;text-align:right;font-size:0.75rem;opacity:0.7;">' + c.views + '</span>' +
        '</div>';
      }).join("");
    }

    function drawPages(pages) {
      var body = document.getElementById("pages-body");
      if (!pages.length) {
        body.innerHTML = '<tr><td colspan="3" style="text-align:center;color:var(--color-muted-foreground);padding:2rem;">No data yet.</td></tr>';
        return;
      }
      body.innerHTML = pages.map(function(p) {
        var rt = p.avgReadTime > 60 ? Math.round(p.avgReadTime / 60) + "m" : Math.round(p.avgReadTime) + "s";
        var display = p.pagePath.length > 50 ? p.pagePath.slice(0, 50) + "…" : p.pagePath;
        return '<tr>' +
          '<td style="font-size:0.8125rem;">' + display + '</td>' +
          '<td style="text-align:right;">' + p.views + '</td>' +
          '<td style="text-align:right;">' + (p.avgReadTime > 0 ? rt : "—") + '</td>' +
        '</tr>';
      }).join("");
    }

    // Period button clicks
    document.querySelectorAll(".period-btn").forEach(function(btn) {
      btn.addEventListener("click", function() { loadAnalytics(parseInt(btn.dataset.days)); });
    });

    // Initial load
    loadAnalytics(7);
  <\/script> `])), maybeRenderHead()) })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/analytics.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/analytics.astro";
const $$url = "/admin/analytics";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Analytics,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
