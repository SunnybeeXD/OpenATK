(() => {
  document.documentElement.classList.add('ctl');
  const proto = HTMLInputElement.prototype;
  const short = v => Math.abs(v) >= 1000 ? `${+(v / 1000).toFixed(1)}K` : String(+v.toFixed(1));

  function ticks(input, host){
    const min = +input.min || 0, max = input.max === '' ? 100 : +input.max;
    const n = input.closest('.dpi-slider') ? 5 : 3;
    host.replaceChildren(...Array.from({length:n}, (_, i) => {
      const s = document.createElement('span');
      s.textContent = short(min + (max - min) * i / (n - 1));
      return s;
    }));
  }
  function slider(input){
    const wrap = document.createElement('span'), marks = document.createElement('span');
    wrap.className = 'rng'; marks.className = 'ticks'; marks.setAttribute('aria-hidden', 'true');
    input.before(wrap); wrap.append(input, marks);
    const paint = () => {
      const min = +input.min || 0, max = input.max === '' ? 100 : +input.max, span = max - min || 1;
      const at = v => Math.min(1, Math.max(0, (v - min) / span));
      const p = at(+input.value), zero = at(0);
      input.style.setProperty('--a', Math.min(p, zero));
      input.style.setProperty('--b', Math.max(p, zero));
    };
    for (const key of ['value', 'min', 'max']){
      const d = Object.getOwnPropertyDescriptor(proto, key);
      Object.defineProperty(input, key, {configurable:true, get(){ return d.get.call(this); },
        set(v){ d.set.call(this, v); if (key !== 'value') ticks(input, marks); paint(); }});
    }
    input.addEventListener('input', paint);
    ticks(input, marks); paint();
  }

  function stepper(btn){
    const dir = +btn.dataset.dir, range = btn.dataset.for && document.getElementById(btn.dataset.for);
    if (!range){
      const host = document.getElementById(btn.dataset.presets);
      btn.addEventListener('click', () => {
        if (host.classList.contains('busy')) return;
        const cur = parseInt(btn.parentNode.querySelector('output').textContent, 10);
        const list = [...host.children].filter(b => dir > 0 ? +b.dataset.value > cur : +b.dataset.value < cur);
        list.sort((a, b) => dir * (a.dataset.value - b.dataset.value))[0]?.click();
      });
      return;
    }
    let timer, commit;
    const settle = () => {
      clearTimeout(commit);
      commit = setTimeout(() => range.dispatchEvent(new Event('change', {bubbles:true})), 300);
    };
    const move = () => {
      if (range.disabled) return false;
      const min = +range.min, max = +range.max, step = +range.step || 50;
      const shown = parseFloat(btn.parentNode.querySelector('input,output').value);
      const cur = Number.isFinite(shown) ? shown : +range.value;
      const k = (cur - min) / step;
      const next = Math.min(max, Math.max(min, min + step * (dir > 0 ? Math.floor(k) + 1 : Math.ceil(k) - 1)));
      if (next === cur) return false;
      range.value = next;
      range.dispatchEvent(new Event('input', {bubbles:true}));
      return true;
    };
    const stop = () => {
      if (timer === undefined) return;
      clearTimeout(timer); timer = undefined;
      settle();
    };
    btn.addEventListener('pointerdown', e => {
      if (e.button || !move()) return;
      clearTimeout(commit);
      const again = wait => { timer = setTimeout(() => { if (btn.disabled || !move()) return; again(70); }, wait); };
      again(200);
    });
    for (const type of ['pointerup', 'pointercancel', 'pointerleave', 'blur']) btn.addEventListener(type, stop);
    addEventListener('blur', stop);
    btn.addEventListener('contextmenu', e => e.preventDefault());
    btn.addEventListener('click', e => { if (!e.detail && move()) settle(); });
  }

  const seen = new WeakSet();
  const size = new ResizeObserver(() => queue());
  let frame = 0;
  const queue = () => { frame ||= requestAnimationFrame(place); };
  function place(){
    frame = 0;
    for (const b of document.querySelectorAll('#segRate button, [data-control=polling]'))
      if (!b.dataset.unit) b.dataset.unit = 'Hz';
    for (const seg of document.querySelectorAll('.seg')){
      if (!seen.has(seg)){ seen.add(seg); size.observe(seg); }
      seg.style.setProperty('--n', seg.children.length || 1);
      const on = seg.querySelector(':scope > button[aria-pressed=true]');
      const show = !!on && on.offsetWidth > 0;
      if (show){
        for (const [k, v] of [['--x', on.offsetLeft], ['--y', on.offsetTop], ['--w', on.offsetWidth], ['--h', on.offsetHeight]])
          seg.style.setProperty(k, v + 'px');
        if (!seg.classList.contains('slid')) seg.offsetWidth;
      }
      seg.classList.toggle('slid', show);
    }
    for (const out of document.querySelectorAll('.dpi [data-mirror]')){
      const text = document.getElementById(out.dataset.mirror).textContent;
      if (out.textContent !== text) out.textContent = text;
    }
  }
  addEventListener('keydown', e => {
    const move = {ArrowLeft:-1, ArrowRight:1}[e.key];
    const b = move && !e.altKey && !e.ctrlKey && !e.metaKey && e.target.closest?.('.seg > button');
    if (!b) return;
    const list = [...b.parentNode.children].filter(x => !x.disabled);
    e.preventDefault();
    list[(list.indexOf(b) + move + list.length) % list.length]?.focus();
  });

  for (const input of document.querySelectorAll('.slider input[type=range]')) slider(input);
  for (const btn of document.querySelectorAll('.dpi .dstep')) stepper(btn);
  new MutationObserver(queue).observe(document.body,
    {subtree:true, childList:true, characterData:true, attributes:true, attributeFilter:['aria-pressed', 'class', 'hidden']});
  queue();
})();
