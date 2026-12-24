// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

// The Turnstone trail's live graph: Graphshell's qualified viewer, imported
// unchanged on request, drawing the host dataset Turnstone's browser capture
// exported. The text reading stays for visitors without WebGL2,
// which the viewer draws through in every browser.
const root = document.querySelector('[data-trail-map]');
if (root) {
  const open = root.querySelector('[data-trail-open]');
  const status = root.querySelector('[data-trail-status]');
  const surface = root.querySelector('[data-trail-surface]');
  const say = (text) => { status.textContent = text; };
  const hasWebGL2 = () => { try { return !!document.createElement('canvas').getContext('webgl2'); } catch { return false; } };
  if (!hasWebGL2()) {
    open.hidden = true;
    say('The live graph needs WebGL2; the list below is the same trail.');
  }
  open.addEventListener('click', async () => {
    open.disabled = true;
    say('Loading the live graph…');
    try {
      const style = document.createElement('link');
      style.rel = 'stylesheet';
      style.href = root.dataset.viewerStyle;
      const styled = new Promise((resolve, reject) => {
        style.onload = resolve;
        style.onerror = () => reject(new Error('viewer stylesheet unavailable'));
      });
      document.head.append(style);
      const data = fetch(root.dataset.datasetSrc).then((response) => {
        if (!response.ok) throw new Error(`dataset HTTP ${response.status}`);
        return response.text();
      });
      const [dataset, , , {graphFrame}] = await Promise.all([
        data, styled, import(root.dataset.viewerRuntime), import(root.dataset.viewerPanel),
      ]);
      const viewer = document.createElement('graphshell-tree');
      viewer.className = 'site-graphshell-viewer';
      viewer.setAttribute('data-presenter', 'browse');
      viewer.setAttribute('data-caption', 'Browsing trail');
      viewer.setAttribute('data-project-link-field', 'page_url');
      viewer.setAttribute('data-dataset', dataset);
      surface.hidden = false;
      surface.append(graphFrame(viewer, dataset, {
        noun: 'pages', links: [['Open the page', 'page_url']], headings: ['Led to', 'Reached from'],
      }));
      open.hidden = true;
      say('');
    } catch (error) {
      open.disabled = false;
      say(`The live graph could not load (${error.message ?? error}); the list below is the same trail.`);
    }
  });
}
