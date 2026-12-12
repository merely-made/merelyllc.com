// The live graph's inspector, drawn by the page (site canvas plan,
// 2026-12-12). The viewer draws only the graph (`data-panel="host"`); this
// panel lists the projects, shows the selected one and its relations, and
// talks to the viewer through its element: it reads `data-selected` and
// `data-inspected` on each `graphshell-selection` event and asks for changes
// through `data-host-request`. Everything here is ordinary HTML, styled by
// site.css, built from the same published history the viewer draws.
const text = (occurrence, field) => occurrence?.values?.[field]?.value ?? '';
const words = (kind) => kind.replace(/_/g, ' ');

function element(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  node.append(...children);
  return node;
}

export function attachPanel(viewer, datasetText) {
  const latest = JSON.parse(datasetText).revisions.at(-1);
  const occurrences = latest.dataset.occurrences;
  const relations = latest.relationships ?? [];
  const byId = new Map(occurrences.map(item => [item.occurrence_id, item]));
  const name = id => text(byId.get(id), 'label') || id;
  const linkCount = id => relations.filter(r => r.from_occurrence === id || r.to_occurrence === id).length;
  const request = value => viewer.setAttribute('data-host-request', value);

  const panel = element('aside', {class: 'graph-panel', 'aria-label': 'Project details'});
  let filter = '';

  function projectButton(id) {
    const button = element('button', {type: 'button', class: 'graph-panel-project'}, name(id));
    button.addEventListener('click', () => request(`select ${id}`));
    return button;
  }

  function list() {
    const input = element('input', {
      type: 'search', class: 'graph-panel-filter', placeholder: 'Filter projects',
      'aria-label': 'Filter projects', value: filter,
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
      element('p', {class: 'graph-panel-eyebrow'}, `${occurrences.length} projects · ${relations.length} links`),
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
    for (const [label, field] of [['Project page', 'project_url'], ['Source', 'github_url']]) {
      const href = text(occurrence, field);
      if (href) links.append(element('a', {href: href.replace(/^https:\/\/merelyllc\.com\//, '/')}, label));
    }
    const clear = element('button', {type: 'button', class: 'graph-panel-clear'}, 'Clear selection');
    clear.addEventListener('click', () => request('clear'));
    links.append(clear);
    return [
      element('p', {class: 'graph-panel-eyebrow'}, [text(occurrence, 'class'), text(occurrence, 'status')].filter(Boolean).join(' · ')),
      element('h4', {}, name(id)),
      element('p', {class: 'graph-panel-summary'}, text(occurrence, 'summary')),
      links,
      element('h5', {}, `Uses · ${uses.length}`),
      element('ul', {class: 'graph-panel-relations'}, ...relationRows(uses, r => r.to_occurrence)),
      element('h5', {}, `Used by · ${usedBy.length}`),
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
