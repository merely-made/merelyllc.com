// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

// The roadmap's live map: Graphshell's qualified viewer, imported unchanged on
// request, drawing the roadmap dataset the site publishes. The frozen scene
// stays the reading for visitors without WebGL2,
// which the viewer draws through in every browser.
const root = document.querySelector('[data-roadmap-map]');
if (root) {
  const open = root.querySelector('[data-roadmap-open]');
  const status = root.querySelector('[data-roadmap-status]');
  const surface = root.querySelector('[data-roadmap-surface]');
  const text = root.querySelector('[data-roadmap-text]');
  const say = (text) => { status.textContent = text; };
  const hasWebGL2 = () => { try { return !!document.createElement('canvas').getContext('webgl2'); } catch { return false; } };
  if (!hasWebGL2()) {
    open.hidden = true;
    if (text) text.open = true;
    say('The live map needs WebGL2; the frozen scene below is the same graph.');
  }
  // The viewer's modules name each other one at a time, and the Wasm comes
  // last. Ask for all of them together, as soon as the button is reached.
  let warmed = false;
  const warm = () => {
    if (warmed) return;
    warmed = true;
    for (const [file, attributes] of [
      ['mount.js', {rel: 'modulepreload'}],
      ['pkg/webgl2/graphshell_web.js', {rel: 'modulepreload'}],
      [root.dataset.viewerPanel, {rel: 'modulepreload'}],
      ['pkg/webgl2/graphshell_web_bg.wasm', {rel: 'preload', as: 'fetch', type: 'application/wasm', crossorigin: 'anonymous'}],
    ]) {
      const link = document.createElement('link');
      for (const [name, value] of Object.entries(attributes)) link.setAttribute(name, value);
      link.href = new URL(file, new URL(root.dataset.viewerRuntime, location.href));
      document.head.append(link);
    }
  };
  // A finger resting on the button may be the start of a scroll.
  open.addEventListener('pointerenter', (event) => { if (event.pointerType !== 'touch') warm(); });
  open.addEventListener('focus', warm);
  // Resolves when the viewer has drawn its first frame, not when it is mounted.
  const drawn = (viewer) => new Promise((resolve, reject) => {
    const check = () => {
      if (viewer.dataset.ready === 'true') resolve();
      else if (viewer.dataset.mountError) reject(new Error(viewer.dataset.mountError));
      else return;
      observer.disconnect();
    };
    const observer = new MutationObserver(check);
    observer.observe(viewer, {attributes: true, attributeFilter: ['data-ready', 'data-mount-error']});
  });
  open.addEventListener('click', async () => {
    open.disabled = true;
    root.setAttribute('aria-busy', 'true');
    say('Loading the live map…');
    warm();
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
      const [dataset, , , {groupedFrame}] = await Promise.all([
        data, styled, import(root.dataset.viewerRuntime), import(root.dataset.viewerPanel),
      ]);
      const viewer = document.createElement('graphshell-tree');
      viewer.className = 'site-graphshell-viewer';
      viewer.setAttribute('data-presenter', 'browse');
      viewer.setAttribute('data-project-link-field', 'detail_url');
      viewer.setAttribute('data-source-link-field', 'source_url');
      surface.hidden = false;
      const ready = drawn(viewer);
      surface.append(groupedFrame(viewer, dataset, {
        groupings: [['Topic', 'topic'], ['Repository', 'repository']],
        labels: false,
        noun: 'items',
        links: [['Read more', 'detail_url'], ['Registry entry', 'source_url']],
        headings: ['Points to', 'Pointed to by'],
        classes: {product: 'Feature', foundation: 'Specification', platform: 'Repository'},
      }));
      await ready;
      open.hidden = true;
      say('');
    } catch (error) {
      surface.hidden = true;
      surface.replaceChildren();
      open.disabled = false;
      if (text) text.open = true;
      say(`The live map could not load (${error.message ?? error}); the frozen scene below is the same graph.`);
    } finally {
      root.removeAttribute('aria-busy');
    }
  });
}
