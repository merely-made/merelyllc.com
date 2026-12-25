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

// The viewer frames a new layout before the items have landed, which can leave
// it tiny. Fit again once they hold still, unless the visitor moved the map or
// chose something else first. The link-pulled layout never holds still.
const settling = new WeakMap();
function arrange(viewer, layout) {
  settling.get(viewer)?.abort();
  ask(viewer, `layout ${layout}`);
  if (layout === 'free') return;
  const stop = new AbortController();
  settling.set(viewer, stop);
  for (const type of ['pointerdown', 'wheel', 'keydown']) {
    viewer.addEventListener(type, () => stop.abort(), {signal: stop.signal, passive: true});
  }
  const places = () => [...viewer.querySelectorAll('[role="group"]')].slice(1)
    .map(node => `${node.offsetLeft},${node.offsetTop},${node.offsetWidth}`).join(' ');
  let last = places(), moved = false, checks = 0;
  const timer = setInterval(() => {
    const now = places();
    if (now !== last) moved = true;
    else if (moved) { stop.abort('settled'); return; }
    last = now;
    if ((checks += 1) > 40) stop.abort();
  }, 250);
  stop.signal.addEventListener('abort', () => {
    clearInterval(timer);
    if (stop.signal.reason === 'settled') ask(viewer, 'fit');
  });
}

const LAYOUTS = [
  ['phyllotaxis.default', 'Spiral'],
  ['grid.default', 'Grid'],
  ['kanban.community', 'Columns by cluster'],
  ['free', 'Pulled by links'],
];

// The viewer colors its areas by the part of an item's id before a slash, in
// five colors. Give each item the group its field names, so an area stands for
// a topic or a repository. Past five groups, the smallest share the last color.
const AREA_COLORS = 5;
function group(datasetText, field) {
  const data = JSON.parse(datasetText);
  const items = data.dataset.occurrences;
  const counts = new Map();
  for (const item of items) counts.set(text(item, field), (counts.get(text(item, field)) ?? 0) + 1);
  let names = [...counts.keys()].sort((a, b) => counts.get(b) - counts.get(a) || a.localeCompare(b));
  const rest = names.length > AREA_COLORS ? names.slice(AREA_COLORS - 1) : [];
  names = names.filter(name => !rest.includes(name)).sort((a, b) => a.localeCompare(b));
  if (rest.length) names.push('Others');
  const ids = new Map(items.map(item => {
    const at = names.indexOf(text(item, field));
    return [item.occurrence_id, `area-${at < 0 ? names.length - 1 : at}/${item.occurrence_id}`];
  }));
  for (const item of items) {
    item.occurrence_id = ids.get(item.occurrence_id);
    if (item.values.occurrence_id) item.values.occurrence_id.value = item.occurrence_id;
  }
  for (const relation of data.relationships) {
    relation.from_occurrence = ids.get(relation.from_occurrence);
    relation.to_occurrence = ids.get(relation.to_occurrence);
  }
  return {datasetText: JSON.stringify(data), names, title: rest.length ? `Others: ${rest.join(', ')}` : ''};
}

// A frame whose areas can be regrouped, by `groupings`: [name, dataset field].
// The viewer reads its dataset once, so choosing a grouping mounts a new one.
export function groupedFrame(viewer, datasetText, {groupings, labels = true, ...options}) {
  const template = viewer.cloneNode(false);
  const frame = element('div', {class: 'graph-frame'});
  let current = groupings[0][1];
  const draw = (viewer, layout) => {
    const grouped = group(datasetText, current);
    viewer.setAttribute('data-dataset', grouped.datasetText);
    viewer.setAttribute('data-panel', 'host');
    viewer.setAttribute('data-labels', labels ? 'rest' : 'hover');
    viewer.setAttribute('data-territory', 'on');
    const key = element('ul', {class: 'graph-key', 'aria-label': 'What the areas stand for'},
      ...grouped.names.map((name, index) => element('li', name === 'Others' ? {title: grouped.title} : {},
        element('span', {style: `background: var(--tabard-color-category-${index + 1})`, 'aria-hidden': 'true'}), name)));
    const areas = element('select', {},
      ...groupings.map(([label, field]) => element('option', {value: field}, label)),
      element('option', {value: ''}, 'Off'));
    areas.value = current;
    areas.addEventListener('change', () => {
      key.hidden = !areas.value;
      viewer.setAttribute('data-territory', areas.value ? 'on' : 'off');
      if (!areas.value || areas.value === current) return;
      current = areas.value;
      labels = viewer.getAttribute('data-labels') === 'rest';
      draw(template.cloneNode(false), viewer.dataset.layout);
      frame.querySelector('.graph-tools-areas select').focus();
    });
    if (layout && layout !== LAYOUTS[0][0]) {
      const opened = new MutationObserver(() => {
        if (viewer.dataset.ready !== 'true') return;
        opened.disconnect();
        // Let the opening layout draw first.
        setTimeout(() => arrange(viewer, layout), 400);
      });
      opened.observe(viewer, {attributes: true, attributeFilter: ['data-ready']});
    }
    frame.replaceChildren(
      attachTools(viewer, element('label', {class: 'graph-tools-areas'}, 'Areas ', areas)),
      key, viewer, attachPanel(viewer, grouped.datasetText, options));
  };
  draw(viewer);
  return frame;
}

// One frame: the toolbar over the graph, the panel beside it.
export function graphFrame(viewer, datasetText, {areas = false, labels = true, ...options} = {}) {
  viewer.setAttribute('data-panel', 'host');
  viewer.setAttribute('data-labels', labels ? 'rest' : 'hover');
  viewer.setAttribute('data-territory', areas ? 'on' : 'off');
  return element('div', {class: 'graph-frame'},
    attachTools(viewer), viewer, attachPanel(viewer, datasetText, options));
}

function attachTools(viewer, areas) {
  // A press on the toolbar also calls off a pending fit.
  const request = value => { settling.get(viewer)?.abort(); ask(viewer, value); };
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

  const layouts = areas ? [...LAYOUTS, ['partition.default', 'Boxes by area']] : LAYOUTS;
  const layout = element('select', {}, ...layouts.map(([value, label]) => element('option', {value}, label)));
  layout.addEventListener('change', () => arrange(viewer, layout.value));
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
    areas ?? toggle('Color areas', 'data-territory', 'on', 'off'),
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
