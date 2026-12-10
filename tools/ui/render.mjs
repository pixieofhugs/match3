// Renders design/ui/mockups/*.dc.html to design/ui/screens/*.png with headless Chromium.
// Usage: node tools/ui/render.mjs [Name ...]   (no names = all)
// The mockups are Design-canvas components; this is a tiny stand-in for their runtime:
// it evaluates renderVals() with data-props defaults, expands {{holes}}, <sc-for> and <sc-if>, then screenshots.
import { readFileSync, writeFileSync, readdirSync, mkdtempSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, resolve } from 'node:path';
import { tmpdir } from 'node:os';

const root = resolve(import.meta.dirname, '../..');
const src = join(root, 'design/ui/mockups');
const out = join(root, 'design/ui/screens');
const tmp = mkdtempSync(join(tmpdir(), 'ui-render-'));
const names = process.argv.slice(2);
const files = readdirSync(src).filter((f) => f.endsWith('.dc.html') && (!names.length || names.includes(f.replace('.dc.html', ''))));

const runtime = `
const SVG = 'http://www.w3.org/2000/svg';
const doc = new DOMParser().parseFromString(SRC, 'text/html');
for (const l of doc.head.querySelectorAll('link[rel=stylesheet]')) document.head.appendChild(document.importNode(l, true));
const helmet = doc.querySelector('x-dc > helmet');
for (const n of [...(helmet ? helmet.children : [])]) document.head.appendChild(document.importNode(n, true));
helmet && helmet.remove();
const script = doc.querySelector('script[data-dc-script]');
const props = JSON.parse(script.getAttribute('data-props') || '{}');
const defaults = {};
for (const k in props) if (props[k] && typeof props[k] === 'object' && 'default' in props[k]) defaults[k] = props[k].default;
class DCLogic { constructor(p) { this.props = p; this.state = {}; } setState(s) { Object.assign(this.state, s); } forceUpdate() {} }
const Component = new Function('DCLogic', script.textContent + '; return Component;')(DCLogic);
const vals = new Component(defaults).renderVals() || {};
const get = (s, p) => { p = p.trim(); if (p === 'true') return true; if (p === 'false') return false; if (/^-?\\d/.test(p)) return +p; return p.split('.').reduce((o, k) => (o == null ? o : o[k]), s); };
const interp = (str, s) => { const w = str.match(/^\\s*\\{\\{([^}]+)\\}\\}\\s*$/); if (w) return get(s, w[1]); return str.replace(/\\{\\{([^}]+)\\}\\}/g, (_, p) => { const v = get(s, p); return v == null ? '' : v; }); };
function expand(node, s, parent) {
  if (node.nodeType === 3) { parent.appendChild(document.createTextNode(interp(node.textContent, s))); return; }
  if (node.nodeType !== 1) return;
  const tag = node.localName;
  if (tag === 'sc-for') {
    const list = interp(node.getAttribute('list'), s) || [];
    const as = node.getAttribute('as');
    list.forEach((it, i) => { const c = Object.assign(Object.create(s), { [as]: it, $index: i }); for (const k of node.childNodes) expand(k, c, parent); });
    return;
  }
  if (tag === 'sc-if') { if (interp(node.getAttribute('value'), s)) for (const k of node.childNodes) expand(k, s, parent); return; }
  const el = node.namespaceURI === SVG ? document.createElementNS(SVG, tag) : document.createElement(tag);
  for (const a of node.attributes) {
    if (/^on[A-Z]/.test(a.name) || a.name.startsWith('hint-')) continue;
    const v = interp(a.value, s);
    if (typeof v !== 'function' && typeof v !== 'object') el.setAttribute(a.name, String(v));
  }
  for (const k of node.childNodes) expand(k, s, el);
  parent.appendChild(el);
}
for (const n of doc.querySelector('x-dc').childNodes) expand(n, vals, document.body);
`;

for (const f of files) {
  const text = readFileSync(join(src, f), 'utf8');
  const m = text.match(/"\$preview":\{"width":(\d+),"height":(\d+)\}/);
  const [w, h] = m ? [m[1], m[2]] : ['390', '844'];
  const page = join(tmp, f.replace('.dc.html', '.html'));
  writeFileSync(page, `<!doctype html><html><head><meta charset="utf-8"><base href="file://${src}/"><style>body{margin:0}</style></head><body><script>const SRC=${JSON.stringify(text).replace(/</g, '\\u003c')};${runtime}</script></body></html>`);
  const png = join(out, f.replace('.dc.html', '.png'));
  execFileSync('chromium', ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--allow-file-access-from-files', `--window-size=${w},${h}`, '--virtual-time-budget=5000', `--screenshot=${png}`, `file://${page}`], { stdio: 'ignore' });
  console.log(png);
}
