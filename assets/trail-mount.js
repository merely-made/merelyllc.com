// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

// The Turnstone trail's live graph: Graphshell's qualified viewer, imported
// unchanged on request, drawing the host dataset Turnstone's browser capture
// exported. The text reading stays for visitors without WebGPU.
const root = document.querySelector('[data-trail-map]');
if (root) {
  const open = root.querySelector('[data-trail-open]');
  const status = root.querySelector('[data-trail-status]');
  const surface = root.querySelector('[data-trail-surface]');
  const say = (text) => { status.textContent = text; };
  if (!navigator.gpu) {
    open.hidden = true;
    say('The live graph needs WebGPU; the list below is the same trail.');
  }
  open.addEventListener('click', async () => {
    open.disabled = true;
    say('Loading the live graph…');
    try {
      if (!await navigator.gpu.requestAdapter()) throw new Error('no WebGPU adapter');
      const style = document.createElement('link');
      style.rel = 'stylesheet';
      style.href = root.dataset.viewerStyle;
      const styled = new Promise((resolve, reject) => {
        style.onload = resolve;
        style.onerror = () => reject(new Error('viewer stylesheet unavailable'));
      });
      document.head.append(style);
      await Promise.all([styled, import(root.dataset.viewerRuntime)]);
      const viewer = document.createElement('graphshell-tree');
      viewer.className = 'site-graphshell-viewer';
      viewer.setAttribute('data-presenter', 'browse');
      viewer.setAttribute('data-caption', 'Browsing trail');
      viewer.setAttribute('data-project-link-field', 'page_url');
      viewer.setAttribute('data-dataset-src', root.dataset.datasetSrc);
      surface.hidden = false;
      surface.append(viewer);
      open.hidden = true;
      say('');
    } catch (error) {
      open.disabled = false;
      say(`The live graph could not load (${error.message ?? error}); the list below is the same trail.`);
    }
  });
}
