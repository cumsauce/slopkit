// slopkit's element kinds in HTML, so a mock is built from the same pieces the app will be.
// A tree is plain data: ui.section({ title: 'Camera' }, ui.number({ label: 'FOV', bind: 'fov', value: 40 })).
// Events are data too, as in slopkit: a click sends an `action`, an edit sends (`bind`, value).
//   kit.mount(container, tree, { action(name), bind(name, value, preview) })
// Kinds marked PROPOSED are not in slopkit yet.
(() => {
  const esc = s => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const ic = (name, size) => (name ? window.icon(name, 'k-icon').replace('<svg ', size ? `<svg style="width:${size}px;height:${size}px" ` : '<svg ') : '');
  const KINDS = ['popover', 'dialog', 'color', 'section', 'row', 'column', 'strip', 'button', 'tool', 'number', 'text', 'toggle', 'choice',
    'slider', 'vector', 'divider', 'note', 'hint', 'label', 'spacer', 'list', 'item', 'avatar', 'status', 'timeline', 'lane', 'clip'];
  window.ui = Object.fromEntries(KINDS.map(type => [type, (props = {}, ...children) =>
    ({ type, ...props, children: children.flat(Infinity).filter(Boolean) })]));

  const el = html => { const t = document.createElement('template'); t.innerHTML = html.trim(); return t.content.firstElementChild; };
  const fill = (node, children, h) => { children.forEach(c => node.appendChild(render(c, h))); return node; };
  const tip = text => (text ? ` data-tip="${esc(text)}"` : '');

  const kinds = {
    // PROPOSED: fold (open or not) and action (on clicking the header) make a section collapsible.
    section: (p, h) => {
      const folds = p.fold != null;
      const n = el(`<section class="k-section ${folds ? 'folds' : ''} ${p.fold === false ? 'closed' : ''}"><header>${folds ? `<span class="k-fold ${p.fold ? 'open' : ''}">${ic('chevron-right')}</span>` : ''}<b>${esc(p.title)}</b>${p.meta ? `<span>${esc(p.meta)}</span>` : ''}</header><div class="k-body"></div></section>`);
      if (folds && p.action) n.firstChild.addEventListener('click', () => h.action(p.action));
      if (p.fold !== false) fill(n.lastChild, p.children, h);
      return n;
    },
    row: (p, h) => fill(el('<div class="k-row"></div>'), p.children, h),
    column: (p, h) => fill(el('<div class="k-column"></div>'), p.children, h),
    spacer: () => el('<div class="k-spacer"></div>'),
    divider: p => el(`<div class="k-divider ${p.vertical ? 'vertical' : ''}"></div>`),
    strip: (p, h) => fill(el(`<div class="k-strip ${p.vertical ? 'vertical' : ''} ${p.flat ? 'flat' : ''}"></div>`), p.children, h),
    note: p => el(`<div class="k-note">${esc(p.text)}</div>`),
    hint: p => el(`<div class="k-hint">${esc(p.text)}</div>`),
    label: p => el(`<div class="k-label ${p.tone || ''} ${p.size || ''} ${p.wrap === false ? 'nowrap' : ''}">${ic(p.icon, p.icon_size)}<span>${esc(p.text)}</span></div>`),
    button: (p, h) => {
      const v = p.variant || 'button';
      const cls = !p.label && p.icon ? 'icon' : v;
      const n = el(`<button class="k-button ${cls} ${p.on ? 'on' : ''}"${tip(p.tip || (!p.label ? p.icon : ''))}${p.disabled ? ' disabled' : ''}>${ic(p.icon)}${p.label ? `<span>${esc(p.label)}</span>` : ''}${p.shortcut ? `<span class="k-shortcut">${esc(p.shortcut)}</span>` : ''}${p.checked ? `<span class="k-check">${ic('check')}</span>` : ''}</button>`);
      if (!p.menu) { n.onclick = () => p.action && h.action(p.action); return n; }
      // A menu, as in the Bevy kit: the children, in a list under the button.
      const anchor = el('<div class="k-anchor menu"></div>');
      anchor.appendChild(n);
      n.onclick = e => {
        e.stopPropagation();
        if (anchor.querySelector('.k-dropdown')) { closeMenus(); return; }
        closeMenus();
        const list = fill(el('<div class="k-dropdown"></div>'), p.children, h);
        list.addEventListener('click', () => closeMenus());
        anchor.appendChild(list);
      };
      return anchor;
    },
    // A tool's children are its flyout, under it (or beside it with `beside`), shown while it is on.
    tool: (p, h) => {
      const b = el(`<button class="k-tool ${p.on ? 'on' : ''} ${p.menu ? 'menu' : ''}"${tip(p.label)}>${p.icon ? ic(p.icon) : esc(p.label)}</button>`);
      b.onclick = () => h.action(p.action);
      if (!p.children.length) return b;
      const n = el(`<div class="k-anchor k-tool-wrap ${p.beside ? 'beside' : ''}"></div>`);
      n.appendChild(b);
      if (p.on) n.appendChild(fill(el('<div class="k-flyout"></div>'), p.children, h));
      return n;
    },
    popover: (p, h) => {
      const n = el(`<div class="k-popover">${p.title ? `<header>${ic(p.icon)}<b>${esc(p.title)}</b></header>` : ''}<div class="k-body"></div></div>`);
      fill(n.lastChild, p.children, h); return n;
    },
    color: (p, h) => {
      const hex = p.value.map(v => Math.round(v * 255).toString(16).padStart(2, '0')).join('');
      const n = el(`<div class="k-field"><label>${esc(p.label)}</label><label class="k-value k-swatch"><i style="background:#${hex}"></i>#${hex}<input type="color" value="#${hex}"></label></div>`);
      n.querySelector('input').onchange = e => { const v = e.target.value; h.bind(p.bind, [1, 3, 5].map(i => parseInt(v.slice(i, i + 2), 16) / 255)); };
      return n;
    },
    // Drawn in place here; the app shows it centred over a dim backdrop.
    dialog: (p, h) => {
      const n = el(`<div class="k-dialog"><header><b>${esc(p.title)}</b><span class="k-spacer"></span></header><div class="k-dialog-main">${(p.pages || []).length ? '<nav></nav>' : ''}<div class="k-body"></div></div><footer><span class="k-spacer"></span></footer></div>`);
      n.querySelector('header').appendChild(render(ui.button({ icon: 'x', tip: 'Close', action: p.close }), h));
      const nav = n.querySelector('nav');
      (p.pages || []).forEach(pg => nav.appendChild(render(ui.button({ label: pg.label, action: pg.action, variant: 'menu', on: pg.on }), h)));
      fill(n.querySelector('.k-body'), p.children, h);
      const foot = n.querySelector('footer');
      const sec = p.secondary || [];
      if (sec.length === 1) foot.prepend(render(ui.button({ label: sec[0].label, action: sec[0].action }), h));
      if (sec.length > 1) foot.prepend(render(ui.button({ label: 'More', icon: 'chevron', tip: sec.map(s => s.label).join(', ') }), h));
      if (p.primary) foot.appendChild(render(ui.button({ label: p.primary.label, action: p.primary.action, variant: 'primary' }), h));
      return n;
    },
    number: (p, h) => {
      const n = el(`<div class="k-field"><label>${esc(p.unit ? `${p.label} (${p.unit})` : p.label)}</label><input class="k-box" type="number" value="${p.value}"${p.min != null ? ` min="${p.min}"` : ''}${p.max != null ? ` max="${p.max}"` : ''} step="any"></div>`);
      n.querySelector('input').onchange = e => h.bind(p.bind, parseFloat(e.target.value));
      return n;
    },
    // text: `lines` (PROPOSED) puts a multi-line box under the label, full width.
    text: (p, h) => {
      const n = p.lines
        ? el(`<div class="k-field lines"><label>${esc(p.label)}</label><textarea class="k-box" rows="${p.lines}">${esc(p.value)}</textarea></div>`)
        : el(`<div class="k-field"><label>${esc(p.label)}</label><input class="k-box" value="${esc(p.value)}"></div>`);
      const box = n.querySelector('.k-box');
      box.onchange = () => h.bind(p.bind, box.value);
      return n;
    },
    toggle: (p, h) => {
      const n = el(`<div class="k-field"><label>${esc(p.label)}</label><button class="k-value ${p.value ? 'on' : ''}">${p.value ? 'On' : 'Off'}</button></div>`);
      n.querySelector('button').onclick = () => h.bind(p.bind, !p.value);
      return n;
    },
    choice: (p, h) => {
      const label = i => (p.labels && p.labels[i]) || p.options[i];
      const at = p.options.indexOf(p.value);
      const n = el(`<div class="k-field"><label>${esc(p.label)}</label><div class="k-anchor"><button class="k-value">${esc(at >= 0 ? label(at) : p.value)}${ic('chevron')}</button></div></div>`);
      const anchor = n.querySelector('.k-anchor');
      anchor.firstChild.onclick = e => {
        e.stopPropagation();
        if (anchor.querySelector('.k-dropdown')) { closeMenus(); return; }
        closeMenus();
        const list = el('<div class="k-dropdown"></div>');
        p.options.forEach((o, i) => {
          const b = el(`<button class="k-button menu"><span>${esc(label(i))}</span>${o === p.value ? `<span class="k-check">${ic('check')}</span>` : ''}</button>`);
          b.onclick = () => { closeMenus(); h.bind(p.bind, o); };
          list.appendChild(b);
        });
        anchor.appendChild(list);
      };
      return n;
    },
    slider: (p, h) => {
      const pct = v => `${((v - p.min) / (p.max - p.min)) * 100}%`;
      const n = el(`<div class="k-slider"><div><span>${esc(p.label)}</span><output>${esc(p.readout ?? p.value)}</output></div><input type="range" min="${p.min}" max="${p.max}" step="${p.step ?? 1}" value="${p.value}" style="--fill:${pct(p.value)}"></div>`);
      const input = n.querySelector('input');
      input.oninput = () => { input.style.setProperty('--fill', pct(+input.value)); h.bind(p.bind, +input.value, true); };
      input.onchange = () => h.bind(p.bind, +input.value, false);
      return n;
    },
    vector: (p, h) => {
      const names = p.labels || ['X', 'Y', 'Z', 'W'];
      const n = el(`<div class="k-vector"><label>${esc(p.label)}</label><div>${p.value.map((v, i) => `<label class="k-axis"><i class="${p.labels ? '' : names[i].toLowerCase()}">${esc(names[i])}</i><input class="k-box" type="number" step="any" value="${v}" style="padding-left:${8 + names[i].length * 7}px"></label>`).join('')}</div></div>`);
      n.querySelectorAll('input').forEach((input, i) => (input.onchange = () => h.bind(`${p.bind}.${i}`, parseFloat(input.value))));
      return n;
    },
    list: (p, h) => {
      const n = el(`<div class="k-list ${p.frame === false ? 'flat' : ''}"${p.max_height ? ` style="max-height:${p.max_height}px"` : ''}></div>`);
      if (!p.children.length && p.empty) n.appendChild(el(`<div class="k-empty">${esc(p.empty)}</div>`));
      fill(n, p.children, h);
      if (!p.add) return n;
      const bar = el('<div class="k-list-bar"></div>');
      bar.appendChild(render(ui.button({ icon: 'plus', tip: 'Add', action: p.add }), h));
      const rm = el(`<button class="k-button icon" ${p.remove ? '' : 'disabled'} data-tip="Remove">−</button>`);
      rm.onclick = () => p.remove && h.action(p.remove);
      bar.appendChild(rm);
      const wrap = el('<div class="k-list-wrap"></div>'); wrap.append(n, bar);
      return wrap;
    },
    item: (p, h) => {
      const tree = p.tree || p.fold != null || p.depth || p.guide;
      const fold = p.fold == null ? (tree ? '<span class="k-fold"></span>' : '') : `<span class="k-fold ${p.fold ? 'open' : ''}" data-part="fold">${ic('chevron-right')}</span>`;
      const check = p.check == null ? '' : `<span class="k-checkbox ${p.check ? 'on' : ''}" data-part="check">${p.check ? ic('check') : ''}</span>`;
      const end = p.end_icon ? `<span class="k-end" data-part="end"${tip(p.end_label)}>${ic(p.end_icon)}</span>` : '';
      const n = el(`<div class="k-item ${p.selected ? 'selected' : ''} ${p.faint ? 'faint' : ''}" style="padding-left:${6 + (p.depth || 0) * 12}px"${tip(p.tip)}${p.drag ? ' draggable="true"' : ''}>${p.guide ? '<i class="k-guide"></i>' : ''}${fold}${check}${ic(p.icon)}<span>${esc(p.label)}</span>${p.meta ? `<span class="k-meta">${esc(p.meta)}</span>` : ''}${end}</div>`);
      n.onclick = e => {
        const part = e.target.closest('[data-part]');
        const a = part ? { fold: p.fold_action, check: p.check_action, end: p.end_action }[part.dataset.part] : p.action;
        if (a) h.action(a);
      };
      return n;
    },
    avatar: (p, h) => {
      const n = el(`<button class="k-avatar ${p.on ? 'on' : ''}" style="background:var(--agent-${(p.seed || 0) % 5})"${tip(p.label)}>${esc(p.initials.toUpperCase())}</button>`);
      n.onclick = () => p.action && h.action(p.action);
      return n;
    },
    // slopkit's viewport_status() piece (tokens.rs), not yet an element kind.
    status: p => el(`<div class="k-status">${esc(p.text)}</div>`),
    timeline: (p, h) => timeline(p, h),
    // A lane or a clip drawn on its own (outside a timeline): one lane of its clips, 1 px a frame.
    lane: (p, h) => timeline({ key: `lane-${p.label}`, frames: 1, fps: 60, frame: -1, children: [p], bare: true }, h),
    clip: (p, h) => kinds.lane({ type: 'lane', label: '', children: [p] }, h),
  };

  function render(node, h) {
    node.children = node.children || []; // slopkit leaves out an empty list
    const kind = kinds[node.type];
    if (!kind) return el(`<div class="k-note">unknown kind ${esc(node.type)}</div>`);
    return kind(node, h);
  }

  // ---------- timeline, lane, clip (PROPOSED) ----------
  // timeline: key, frames, fps, frame, bind (the playhead), extent (frames shown); children: lanes.
  // lane: label, icon, selected, action (on clicking its label); children: clips.
  // clip: one thing on a lane, drawn by one function whatever its variant.
  //   variant: span (start to end, with a label; `edges` to trim) | key (a diamond at start) |
  //   tick (a thin mark at start: a point in data, such as an event) | graph (numbers over time
  //   from start to end: `points` [[frame, value]], scaled to `min`..`max`, else to their own range).
  //   A value that holds over a range (who leads, a gear) is a span with the value as its label.
  //   state, how sure its place is: missing for known;
  //   estimate (hatched: a length guessed, e.g. from words); pending (outlined: waits on
  //   something not yet known, drawn at a guess); stale (dim: from results that are out of date).
  //   anchor: the frame it hangs off, drawn as a link. tip, selected, action on click; drag
  //   names the bind that gets { start, end } while dragged (preview) and when let go.
  const zoom = {};
  function timeline(p, h) {
    const lanes = p.children.filter(c => c.type === 'lane');
    lanes.forEach(l => (l.children = l.children || []));
    const extent = p.extent || p.frames;
    const n = el(`<div class="k-timeline ${p.bare ? 'bare' : ''}" data-key="${esc(p.key)}"><div class="k-lanes-head">${lanes.map((l, li) => `<div class="k-lane-label ${l.selected ? 'selected' : ''} ${l.action ? 'pick' : ''}" data-lane="${li}">${ic(l.icon)}${esc(l.label)}</div>`).join('')}</div><div class="k-scroll"><div class="k-track"></div></div></div>`);
    const scroll = n.querySelector('.k-scroll'), track = n.querySelector('.k-track');
    n.querySelector('.k-lanes-head').addEventListener('click', e => {
      const label = e.target.closest('[data-lane]');
      const a = label && lanes[+label.dataset.lane].action;
      if (a) h.action(a);
    });
    const ppf = () => (p.bare ? 1 : zoom[p.key] || 0.3);
    const x = f => f * ppf();
    const draw = () => {
      // The smallest step in seconds that leaves room for a time label (about 64 px).
      const step = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600].find(s => s * ppf() * p.fps >= 64) || 600;
      let ticks = '';
      for (let s = 0; s * p.fps <= extent; s += step / 2) {
        const major = Number.isInteger(s / step);
        ticks += `<div class="k-tick ${major ? 'major' : ''}" style="left:${x(s * p.fps)}px">${major ? `<span>${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}</span>` : ''}</div>`;
      }
      const item = (it, li, ii) => {
        const v = it.variant || 'span';
        const cls = `k-clip ${v} ${it.state ? `is-${it.state}` : ''} ${it.selected ? 'selected' : ''}`;
        const link = it.anchor == null ? '' : `<div class="k-link ${it.state ? `is-${it.state}` : ''}" style="left:${x(Math.min(it.anchor, it.start))}px;width:${Math.abs(x(it.start - it.anchor))}px"></div><div class="k-anchor-dot ${it.state ? `is-${it.state}` : ''}" style="left:${x(it.anchor)}px"></div>`;
        const width = v === 'span' || v === 'graph' ? `;width:${Math.max(2, x(it.end - it.start) - (v === 'span' ? 3 : 0))}px` : '';
        const body = v === 'graph' ? graph(it) : v === 'span' ? `${it.edges ? '<span class="k-edge l" data-edge="l"></span>' : ''}${esc(it.label)}${it.edges ? '<span class="k-edge r" data-edge="r"></span>' : ''}` : '';
        return `${link}<div class="${cls}" style="left:${x(it.start)}px${width}" data-item="${li}.${ii}"${tip(it.tip)}>${body}</div>`;
      };
      // Like a graph editor's curve: a thin line with a dot on each point (when they have room)
      // over a faint line at its low value.
      const graph = it => {
        const vals = it.points.map(q => q[1]);
        const lo = it.min ?? Math.min(...vals), hi = it.max ?? Math.max(...vals), H = 20, W = x(it.end - it.start);
        const y = v => (H - (v - lo) / ((hi - lo) || 1) * H).toFixed(1);
        const pts = it.points.map(([f, v]) => [x(f - it.start).toFixed(1), y(v)]);
        const dots = W / pts.length >= 8 ? pts.map(([px, py]) => `<circle cx="${px}" cy="${py}" r="1.5" />`).join('') : '';
        return `<svg width="${W}" height="${H}" viewBox="0 0 ${W} ${H}"><line class="grid" x1="0" x2="${W}" y1="${H}" y2="${H}" /><polyline points="${pts.map(q => q.join(',')).join(' ')}" />${dots}</svg>`;
      };
      const far = Math.max(extent, ...lanes.flatMap(l => l.children.map(c => c.end ?? c.start)));
      track.style.width = `${x(p.bare ? far + 10 : extent)}px`;
      track.innerHTML = (p.bare ? '' : `<div class="k-ruler">${ticks}</div>`)
        + lanes.map((l, li) => `<div class="k-lane">${l.children.map((it, ii) => item(it, li, ii)).join('')}</div>`).join('')
        + (p.bare ? '' : `<div class="k-playhead" style="left:${x(p.frame)}px"></div>`);
    };
    if (!p.bare && !zoom[p.key]) requestAnimationFrame(() => { zoom[p.key] = (scroll.clientWidth - 16) / extent; draw(); });
    draw();

    const frameAt = e => Math.round((e.clientX - track.getBoundingClientRect().left) / ppf());
    const clampF = f => Math.max(0, Math.min(p.frames - 1, f));
    const follow = (move, done) => {
      const up = e => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); done && done(e); };
      addEventListener('pointermove', move); addEventListener('pointerup', up);
    };
    track.addEventListener('pointerdown', e => {
      const hit = e.target.closest('[data-item]');
      if (!hit) {
        if (p.bare) return;
        h.bind(p.bind, clampF(frameAt(e)), true);
        follow(ev => h.bind(p.bind, clampF(frameAt(ev)), true));
        return;
      }
      const [li, ii] = hit.dataset.item.split('.').map(Number);
      const it = lanes[li].children[ii];
      if (it.action) h.action(it.action);
      if (!it.drag) return;
      const edge = e.target.dataset.edge, f0 = frameAt(e), s0 = it.start, e0 = it.end;
      let last = null;
      const at = ev => {
        const d = frameAt(ev) - f0;
        if (edge === 'l') return { start: Math.min(s0 + d, e0 - 6), end: e0 };
        if (edge === 'r') return { start: s0, end: Math.max(e0 + d, s0 + 6) };
        return { start: clampF(s0 + d), end: e0 == null ? undefined : clampF(s0 + d) + (e0 - s0) };
      };
      follow(ev => {
        last = at(ev);
        hit.style.left = `${x(last.start)}px`;
        if (last.end != null) hit.style.width = `${Math.max(2, x(last.end - last.start) - 1)}px`;
        h.bind(it.drag, last, true);
      },
        () => last && h.bind(it.drag, last, false));
    });
    scroll.addEventListener('wheel', e => {
      if (!(e.ctrlKey || e.metaKey)) return;
      e.preventDefault();
      const ax = e.clientX - scroll.getBoundingClientRect().left, f = (scroll.scrollLeft + ax) / ppf();
      zoom[p.key] = Math.max(0.05, Math.min(8, ppf() * (e.deltaY < 0 ? 1.15 : 1 / 1.15)));
      draw(); scroll.scrollLeft = f * ppf() - ax;
    }, { passive: false });
    n.kitSetFrame = frame => {
      p.frame = frame;
      const ph = track.querySelector('.k-playhead');
      if (ph) ph.style.left = `${x(frame)}px`;
      const px = x(frame);
      if (px > scroll.scrollLeft + scroll.clientWidth - 40 || px < scroll.scrollLeft) scroll.scrollLeft = px - 80;
    };
    n.kitZoom = k => { zoom[p.key] = Math.max(0.05, Math.min(8, ppf() * k)); draw(); n.kitSetFrame(p.frame); };
    return n;
  }

  // ---------- mounting ----------
  function closeMenus() { document.querySelectorAll('.k-dropdown').forEach(d => d.remove()); }
  addEventListener('click', closeMenus);

  window.kit = {
    mount(container, tree, h) {
      const scrolls = {};
      container.querySelectorAll('[data-key] .k-scroll').forEach(s => (scrolls[s.closest('[data-key]').dataset.key] = s.scrollLeft));
      const keep = container.scrollTop;
      container.replaceChildren();
      container.classList.add('k');
      [].concat(tree).filter(Boolean).forEach(t => container.appendChild(render(t, h)));
      container.querySelectorAll('[data-key] .k-scroll').forEach(s => { const k = s.closest('[data-key]').dataset.key; if (k in scrolls) s.scrollLeft = scrolls[k]; });
      container.scrollTop = keep;
    },
  };

  // Tool labels and button tips on hover.
  const tipEl = document.createElement('div');
  tipEl.className = 'k-tip'; tipEl.hidden = true;
  addEventListener('DOMContentLoaded', () => document.body.appendChild(tipEl));
  addEventListener('pointerover', e => {
    const t = e.target.closest && e.target.closest('[data-tip]');
    if (!t) { tipEl.hidden = true; return; }
    tipEl.textContent = t.dataset.tip; tipEl.hidden = false;
    const r = t.getBoundingClientRect();
    tipEl.style.left = `${Math.max(8, Math.min(r.left, innerWidth - 310))}px`;
    tipEl.style.top = `${r.top > 50 ? r.top - tipEl.offsetHeight - 6 : r.bottom + 6}px`;
  });
})();
