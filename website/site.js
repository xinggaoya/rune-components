/* Rune Components — official website behaviour (theme toggle, docs nav, component catalog, copy buttons). */
(function () {
  'use strict';

  var root = document.documentElement;
  var SUN =
    '<svg width="17" height="17" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="8" cy="8" r="2.9"/><path d="M8 1.6v1.6M8 12.8v1.6M1.6 8h1.6M12.8 8h1.6M3.5 3.5l1.15 1.15M11.35 11.35l1.15 1.15M12.5 3.5l-1.15 1.15M4.65 11.35 3.5 12.5"/></svg>';
  var MOON =
    '<svg width="17" height="17" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M13.25 9.6A5.5 5.5 0 0 1 6.4 2.75 5.5 5.5 0 1 0 13.25 9.6Z"/></svg>';

  function paintThemeButton(btn) {
    if (!btn) return;
    var light = root.getAttribute('data-theme') === 'light';
    btn.innerHTML = light ? MOON : SUN;
    btn.setAttribute('aria-label', light ? '切换到暗色主题' : '切换到亮色主题');
    btn.setAttribute('title', light ? '切换到暗色主题' : '切换到亮色主题');
  }

  function initTheme() {
    var btn = document.getElementById('theme-toggle');
    paintThemeButton(btn);
    if (btn) {
      btn.addEventListener('click', function () {
        var next = root.getAttribute('data-theme') === 'light' ? 'dark' : 'light';
        root.setAttribute('data-theme', next);
        try {
          localStorage.setItem('rc-theme', next);
        } catch (e) {}
        paintThemeButton(btn);
      });
    }
  }

  function initMobileNav() {
    var toggle = document.getElementById('menu-toggle');
    var links = document.getElementById('nav-links');
    if (!toggle || !links) return;
    toggle.addEventListener('click', function () {
      var open = links.classList.toggle('open');
      toggle.setAttribute('aria-expanded', String(open));
    });
  }

  function initCopyButtons() {
    document.querySelectorAll('.copy-btn').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var block = btn.closest('.code-block');
        var pre = block && block.querySelector('pre');
        if (!pre) return;
        var text = pre.innerText;
        var done = function () {
          var old = btn.textContent;
          btn.textContent = '已复制';
          setTimeout(function () {
            btn.textContent = old;
          }, 1400);
        };
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(done, function () {});
        } else {
          var ta = document.createElement('textarea');
          ta.value = text;
          document.body.appendChild(ta);
          ta.select();
          try {
            document.execCommand('copy');
            done();
          } catch (e) {}
          document.body.removeChild(ta);
        }
      });
    });
  }

  function initSidebarSpy() {
    var links = Array.prototype.slice.call(document.querySelectorAll('.sidebar a[href^="#"]'));
    if (links.length === 0) return;
    var byId = {};
    links.forEach(function (a) {
      byId[a.getAttribute('href').slice(1)] = a;
    });
    var targets = Object.keys(byId)
      .map(function (id) {
        return document.getElementById(id);
      })
      .filter(Boolean);
    if (targets.length === 0) return;
    var setActive = function (id) {
      links.forEach(function (a) {
        a.classList.toggle('active', a === byId[id]);
      });
    };
    setActive(targets[0].id);
    var onScroll = function () {
      var current = targets[0].id;
      var offset = 120;
      for (var i = 0; i < targets.length; i++) {
        if (targets[i].getBoundingClientRect().top - offset <= 0) current = targets[i].id;
      }
      setActive(current);
    };
    var ticking = false;
    window.addEventListener('scroll', function () {
      if (ticking) return;
      ticking = true;
      window.requestAnimationFrame(function () {
        ticking = false;
        onScroll();
      });
    }, { passive: true });
  }

  function initCatalog() {
    var rootEl = document.getElementById('comp-root');
    if (!rootEl || !window.RC_COMPONENTS) return;
    var search = document.getElementById('comp-search');
    var chips = Array.prototype.slice.call(document.querySelectorAll('.chip[data-cat]'));
    var countEl = document.getElementById('comp-count');
    var emptyEl = document.getElementById('comp-empty');
    var data = window.RC_COMPONENTS;
    var activeCat = 'all';

    var html = '';
    data.forEach(function (cat) {
      html += '<section class="comp-section" id="' + cat.id + '" data-cat="' + cat.id + '">';
      html += '<div class="comp-section-head"><h2>' + cat.title + '</h2><span>' + cat.subtitle + '</span></div>';
      html += '<div class="comp-grid">';
      cat.items.forEach(function (item) {
        var needle = (item.name + ' ' + item.summary + ' ' + (item.api || '') + ' ' + (item.note || '')).toLowerCase();
        var pill = item.status === 'stable'
          ? '<span class="pill stable">已实现</span>'
          : '<span class="pill partial">细节暂缓</span>';
        html += '<article class="component-card" data-cat="' + cat.id + '" data-search="' + escapeAttr(needle) + '">';
        html += '<div class="comp-card-head"><h3>' + item.name + '</h3>' + pill + '</div>';
        html += '<p>' + item.summary + '</p>';
        if (item.api) html += '<div class="api">' + escapeHtml(item.api) + '</div>';
        if (item.note) html += '<div class="note">暂缓：' + item.note + '</div>';
        html += '</article>';
      });
      html += '</div></section>';
    });
    rootEl.innerHTML = html;

    var cards = Array.prototype.slice.call(rootEl.querySelectorAll('.component-card'));
    var sections = Array.prototype.slice.call(rootEl.querySelectorAll('.comp-section'));

    function applyFilter() {
      var q = (search && search.value ? search.value : '').trim().toLowerCase();
      var shown = 0;
      cards.forEach(function (card) {
        var okCat = activeCat === 'all' || card.getAttribute('data-cat') === activeCat;
        var okText = q === '' || card.getAttribute('data-search').indexOf(q) !== -1;
        var visible = okCat && okText;
        card.classList.toggle('hidden', !visible);
        if (visible) shown += 1;
      });
      sections.forEach(function (section) {
        var any = section.querySelector('.component-card:not(.hidden)');
        section.style.display = any ? '' : 'none';
      });
      if (countEl) countEl.textContent = '显示 ' + shown + ' / ' + cards.length + ' 项组件能力';
      if (emptyEl) emptyEl.classList.toggle('show', shown === 0);
    }

    if (search) search.addEventListener('input', applyFilter);
    chips.forEach(function (chip) {
      chip.addEventListener('click', function () {
        activeCat = chip.getAttribute('data-cat');
        chips.forEach(function (c) {
          c.classList.toggle('active', c === chip);
        });
        applyFilter();
      });
    });
    applyFilter();
  }

  function escapeHtml(s) {
    return String(s)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;');
  }

  function escapeAttr(s) {
    return escapeHtml(s).replace(/"/g, '&quot;');
  }

  function initFooterYear() {
    document.querySelectorAll('[data-year]').forEach(function (el) {
      el.textContent = String(new Date().getFullYear());
    });
  }

  document.addEventListener('DOMContentLoaded', function () {
    initTheme();
    initMobileNav();
    initCopyButtons();
    initSidebarSpy();
    initCatalog();
    initFooterYear();
  });
})();
