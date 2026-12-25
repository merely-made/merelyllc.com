// The live graph's toolbar and inspector, drawn by the page (site canvas plan,
// 2026-12-12). The viewer draws only the graph (`data-panel="host"`). The
// toolbar holds every option; the panel lists the nodes and shows the selected
// one with its relations. Both talk to the viewer through its element: they
// read `data-selected`, `data-inspected`, `data-layout` and `data-paused`, and
// ask for changes through `data-host-request`. Everything here is ordinary
// HTML, styled by site.css, built from the same dataset the viewer draws.
const text = (occurrence, field) => occurrence?.values?.[field]?.value ?? '';
const words = (kind) => kind.replace(/_/g, ' ');

function element(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  node.append(...children);
  return node;
}

// The viewer takes one request a frame and clears the attribute when it has it.
// Hold later ones until then, so quick presses all count on a slow computer.
const waiting = new WeakMap();
function ask(viewer, value) {
  let queue = waiting.get(viewer);
  if (!queue) {
    queue = [];
    waiting.set(viewer, queue);
    new MutationObserver(() => {
      if (queue.length && !viewer.hasAttribute('data-host-request')) viewer.setAttribute('data-host-request', queue.shift());
    }).observe(viewer, {attributes: true, attributeFilter: ['data-host-request']});
  }
  if (queue.length || viewer.hasAttribute('data-host-request')) queue.push(value);
  else viewer.setAttribute('data-host-request', value);
}

const LAYOUTS = [
  ['phyllotaxis.default', 'Spiral'],
  ['grid.default', 'Grid'],
  ['kanban.community', 'Columns by cluster'],
  ['free', 'Pulled by links'],
];

// One frame: the toolbar over the graph, the panel beside it.
export function graphFrame(viewer, datasetText, {areas = false, labels = true, ...options} = {}) {
  viewer.setAttribute('data-panel', 'host');
  viewer.setAttribute('data-labels', labels ? 'rest' : 'hover');
  viewer.setAttribute('data-territory', areas ? 'on' : 'off');
  return element('div', {class: 'graph-frame'},
    attachTools(viewer), viewer, attachPanel(viewer, datasetText, options));
}

function attachTools(viewer) {
  const request = value => ask(viewer, value);
  const button = (label, act, attributes = {}) => {
    const node = element('button', {type: 'button', ...attributes}, label);
    node.addEventListener('click', () => act(node));
    return node;
  };
  const toggle = (label, attribute, on, off) => button(label, node => {
    const pressed = node.getAttribute('aria-pressed') !== 'true';
    node.setAttribute('aria-pressed', pressed);
    viewer.setAttribute(attribute, pressed ? on : off);
  }, {'aria-pressed': viewer.getAttribute(attribute) === on});

  const layout = element('select', {}, ...LAYOUTS.map(([value, label]) => element('option', {value}, label)));
  layout.addEventListener('change', () => request(`layout ${layout.value}`));
  const motion = button('Pause', () => request(viewer.dataset.paused === 'true' ? 'play' : 'pause'));
  const follow = () => {
    if (viewer.dataset.layout) layout.value = viewer.dataset.layout;
    // Only this layout keeps moving; the others arrive and hold still.
    motion.hidden = viewer.dataset.layout !== 'free';
    motion.textContent = viewer.dataset.paused === 'true' ? 'Resume' : 'Pause';
  };
  new MutationObserver(follow).observe(viewer, {attributes: true, attributeFilter: ['data-layout', 'data-paused']});
  follow();
  return element('div', {class: 'graph-tools', role: 'group', 'aria-label': 'Graph options'},
    element('label', {}, 'Layout ', layout),
    toggle('Labels', 'data-labels', 'rest', 'hover'),
    toggle('Color areas', 'data-territory', 'on', 'off'),
    motion,
    element('span', {class: 'graph-tools-zoom'},
      button('−', () => request('zoom-out'), {'aria-label': 'Zoom out'}),
      button('+', () => request('zoom-in'), {'aria-label': 'Zoom in'}),
      button('Fit', () => request('fit'))));
}

export function attachPanel(viewer, datasetText, {
  noun = 'projects',
  links: linkFields = [['Project page', 'project_url'], ['Source', 'github_url']],
  headings: [outgoing, incoming] = ['Uses', 'Used by'],
  classes = {},
} = {}) {
  const data = JSON.parse(datasetText);
  const last = data.revisions?.at(-1);
  const latest = last?.dataset ? last : data;
  const occurrences = latest.dataset.occurrences;
  const relations = latest.relationships ?? [];
  const byId = new Map(occurrences.map(item => [item.occurrence_id, item]));
  const name = id => text(byId.get(id), 'label') || id;
  const linkCount = id => relations.filter(r => r.from_occurrence === id || r.to_occurrence === id).length;
  const request = value => ask(viewer, value);

  const panel = element('aside', {class: 'graph-panel', 'aria-label': noun === 'projects' ? 'Project details' : 'Details'});
  let filter = '';

  function projectButton(id) {
    const button = element('button', {type: 'button', class: 'graph-panel-project'}, name(id));
    button.addEventListener('click', () => request(`select ${id}`));
    return button;
  }

  function list() {
    const input = element('input', {
      type: 'search', class: 'graph-panel-filter', placeholder: `Filter ${noun}`,
      'aria-label': `Filter ${noun}`, value: filter,
    });
    const rows = element('ul', {class: 'graph-panel-list'});
    const fill = () => {
      const query = filter.trim().toLowerCase();
      rows.replaceChildren(...occurrences
        .filter(item => !query || name(item.occurrence_id).toLowerCase().includes(query))
        .sort((a, b) => name(a.occurrence_id).localeCompare(name(b.occurrence_id)))
        .map(item => {
          const count = linkCount(item.occurrence_id);
          return element('li', {}, projectButton(item.occurrence_id),
            element('span', {class: 'graph-panel-count'}, `${count} ${count === 1 ? 'link' : 'links'}`));
        }));
    };
    input.addEventListener('input', () => { filter = input.value; fill(); });
    fill();
    return [
      element('p', {class: 'graph-panel-eyebrow'}, `${occurrences.length} ${noun} · ${relations.length} links`),
      input, rows,
    ];
  }

  function relationRows(items, other) {
    if (!items.length) return [element('li', {class: 'graph-panel-none'}, 'None recorded.')];
    return items.map(relation => element('li', {},
      element('span', {class: 'graph-panel-kind'}, words(relation.kind)), ' ', projectButton(other(relation)),
      relation.provenance?.method?.endsWith('.curated') ? element('em', {}, 'curated') : ''));
  }

  function details(id) {
    const occurrence = byId.get(id);
    const uses = relations.filter(r => r.from_occurrence === id);
    const usedBy = relations.filter(r => r.to_occurrence === id);
    const links = element('p', {class: 'graph-panel-links'});
    for (const [label, field] of linkFields) {
      const href = text(occurrence, field);
      if (href) links.append(element('a', {href: href.replace(/^https:\/\/merelyllc\.com\//, '/')}, label));
    }
    const clear = element('button', {type: 'button', class: 'graph-panel-clear'}, 'Clear selection');
    clear.addEventListener('click', () => request('clear'));
    links.append(clear);
    return [
      element('p', {class: 'graph-panel-eyebrow'}, [classes[text(occurrence, 'class')] ?? text(occurrence, 'class'), text(occurrence, 'status')].filter(Boolean).join(' · ')),
      element('h4', {}, name(id)),
      element('p', {class: 'graph-panel-summary'}, text(occurrence, 'summary')),
      links,
      element('h5', {}, `${outgoing} · ${uses.length}`),
      element('ul', {class: 'graph-panel-relations'}, ...relationRows(uses, r => r.to_occurrence)),
      element('h5', {}, `${incoming} · ${usedBy.length}`),
      element('ul', {class: 'graph-panel-relations'}, ...relationRows(usedBy, r => r.from_occurrence)),
    ];
  }

  function render() {
    const inspected = viewer.getAttribute('data-inspected');
    panel.replaceChildren(...(inspected && byId.has(inspected) ? details(inspected) : list()));
  }
  viewer.addEventListener('graphshell-selection', render);
  render();
  return panel;
}
