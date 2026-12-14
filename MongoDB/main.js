/* ==========================================================
   MongoDB Learning Site — shared main.js
   1) Copy-to-clipboard buttons on every <pre><code> block
   2) Ctrl+F replacement: in-page search with highlighting
   3) Active link highlighting in the sidebar
   ========================================================== */

document.addEventListener('DOMContentLoaded', function () {
  addCopyButtons();
  highlightActiveSidebarLink();
  setupPageSearch();
});

/* ---------- 1) Copy to clipboard ---------- */
function addCopyButtons() {
  var blocks = document.querySelectorAll('pre');
  blocks.forEach(function (pre) {
    // wrap so the button can be positioned relative to this block
    var wrap = document.createElement('div');
    wrap.className = 'code-wrap';
    pre.parentNode.insertBefore(wrap, pre);
    wrap.appendChild(pre);

    var btn = document.createElement('button');
    btn.className = 'copy-btn';
    btn.type = 'button';
    btn.textContent = 'Copy';
    btn.addEventListener('click', function () {
      var codeEl = pre.querySelector('code') || pre;
      var text = codeEl.textContent;
      copyText(text).then(function () {
        btn.textContent = 'Copied!';
        btn.classList.add('copied');
        setTimeout(function () {
          btn.textContent = 'Copy';
          btn.classList.remove('copied');
        }, 1500);
      });
    });
    wrap.appendChild(btn);
  });
}

function copyText(text) {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    return navigator.clipboard.writeText(text).catch(function () {
      return fallbackCopy(text);
    });
  }
  return fallbackCopy(text);
}

function fallbackCopy(text) {
  return new Promise(function (resolve) {
    var ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand('copy'); } catch (e) { /* ignore */ }
    document.body.removeChild(ta);
    resolve();
  });
}

/* ---------- 2) In-page search (Ctrl+F replacement) ---------- */
function setupPageSearch() {
  var box = document.createElement('div');
  box.className = 'page-search-box';
  box.innerHTML =
    '<input type="text" placeholder="Find on page..." aria-label="Find on page">' +
    '<span class="count">0 / 0</span>' +
    '<button type="button" data-action="prev" title="Previous match">&uarr;</button>' +
    '<button type="button" data-action="next" title="Next match">&darr;</button>' +
    '<button type="button" data-action="close" title="Close">&times;</button>';
  document.body.appendChild(box);

  var input = box.querySelector('input');
  var countEl = box.querySelector('.count');
  var matches = [];
  var currentIndex = -1;
  var contentRoot = document.querySelector('.content') || document.body;

  function clearHighlights() {
    var marks = contentRoot.querySelectorAll('mark.page-search-hit');
    marks.forEach(function (m) {
      var parent = m.parentNode;
      parent.replaceChild(document.createTextNode(m.textContent), m);
      parent.normalize();
    });
    matches = [];
    currentIndex = -1;
  }

  function runSearch(term) {
    clearHighlights();
    if (!term) {
      countEl.textContent = '0 / 0';
      return;
    }
    var walker = document.createTreeWalker(contentRoot, NodeFilter.SHOW_TEXT, {
      acceptNode: function (node) {
        if (!node.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
        if (node.parentNode.closest('.page-search-box')) return NodeFilter.FILTER_REJECT;
        if (node.parentNode.tagName === 'SCRIPT' || node.parentNode.tagName === 'STYLE') return NodeFilter.FILTER_REJECT;
        return NodeFilter.FILTER_ACCEPT;
      }
    });

    var termLower = term.toLowerCase();
    var textNodes = [];
    var n;
    while ((n = walker.nextNode())) textNodes.push(n);

    textNodes.forEach(function (node) {
      var text = node.nodeValue;
      var lower = text.toLowerCase();
      var idx = lower.indexOf(termLower);
      if (idx === -1) return;

      var frag = document.createDocumentFragment();
      var lastEnd = 0;
      while (idx !== -1) {
        frag.appendChild(document.createTextNode(text.slice(lastEnd, idx)));
        var mark = document.createElement('mark');
        mark.className = 'page-search-hit';
        mark.textContent = text.slice(idx, idx + term.length);
        frag.appendChild(mark);
        matches.push(mark);
        lastEnd = idx + term.length;
        idx = lower.indexOf(termLower, lastEnd);
      }
      frag.appendChild(document.createTextNode(text.slice(lastEnd)));
      node.parentNode.replaceChild(frag, node);
    });

    countEl.textContent = matches.length ? ('0 / ' + matches.length) : '0 / 0';
    if (matches.length) {
      currentIndex = 0;
      focusMatch();
    }
  }

  function focusMatch() {
    matches.forEach(function (m) { m.classList.remove('current'); });
    if (currentIndex < 0 || currentIndex >= matches.length) return;
    var m = matches[currentIndex];
    m.classList.add('current');
    m.scrollIntoView({ block: 'center', behavior: 'smooth' });
    countEl.textContent = (currentIndex + 1) + ' / ' + matches.length;
  }

  function nextMatch() {
    if (!matches.length) return;
    currentIndex = (currentIndex + 1) % matches.length;
    focusMatch();
  }

  function prevMatch() {
    if (!matches.length) return;
    currentIndex = (currentIndex - 1 + matches.length) % matches.length;
    focusMatch();
  }

  function openBox() {
    box.classList.add('open');
    input.focus();
    input.select();
  }

  function closeBox() {
    box.classList.remove('open');
    clearHighlights();
    input.value = '';
    countEl.textContent = '0 / 0';
  }

  document.addEventListener('keydown', function (e) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      openBox();
    } else if (e.key === 'Escape' && box.classList.contains('open')) {
      closeBox();
    } else if (e.key === 'Enter' && document.activeElement === input) {
      if (e.shiftKey) prevMatch(); else nextMatch();
    }
  });

  input.addEventListener('input', function () {
    runSearch(input.value.trim());
  });

  box.addEventListener('click', function (e) {
    var action = e.target.getAttribute('data-action');
    if (action === 'next') nextMatch();
    else if (action === 'prev') prevMatch();
    else if (action === 'close') closeBox();
  });
}

/* ---------- 3) Active sidebar link highlighting ---------- */
function highlightActiveSidebarLink() {
  var here = window.location.pathname.split('/').pop() || 'homepage.html';
  var links = document.querySelectorAll('.sidebar a');
  links.forEach(function (a) {
    var href = a.getAttribute('href');
    if (href === here) {
      a.classList.add('active');
    }
  });
}
