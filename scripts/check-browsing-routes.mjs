import assert from 'node:assert/strict';

// The graph's options are ordinary page controls (assets/graph-panel.js). Drive
// them with real input and read the outcome from the viewer: its attributes and
// the painted-node rectangles its accessibility mirror exposes.
export async function checkBrowsingRoutes(page, viewer, {touch = false, pauseForCapture = false} = {}) {
  const tools = page.getByRole('group', {name: 'Graph options', exact: true});
  const layout = tools.getByRole('combobox', {name: 'Layout', exact: true});
  const graph = viewer.getByRole('group', {name: /^\d+ of \d+ shown$/});
  const control = name => tools.getByRole('button', {name, exact: true});
  const results = [];
  await tools.waitFor();
  // The mirror exposes projects as buttons; the retired controls must be gone.
  for (const name of ['Graph commands', 'Graph tools', 'Fit graph', 'View controls', 'Graph menu', 'Choose projects']) {
    assert.equal(await viewer.getByRole('button', {name, exact: true}).count(), 0, `the viewer paints no ${name} button`);
  }
  assert.equal(await viewer.getByRole('dialog').count(), 0, 'the viewer paints no dialog');

  async function use(name) {
    const button = control(name);
    if (touch) {
      await button.scrollIntoViewIfNeeded();
      const box = await button.boundingBox();
      assert.ok(box && box.width > 0 && box.height >= 44, `${name}: touch target is at least 44px high`);
      await button.tap();
    } else {
      await button.focus();
      await page.keyboard.press('Enter');
    }
  }
  const attribute = (name, value) => page.waitForFunction(
    ([name, value]) => document.querySelector('graphshell-tree').getAttribute(name) === value,
    [name, value], {timeout: 30000, polling: 100});
  // A slow renderer can take seconds to draw a frame: wait until the viewer has
  // taken every request, then until two readings agree.
  async function geometry() {
    await page.waitForFunction(() => !document.querySelector('graphshell-tree').hasAttribute('data-host-request'),
      null, {timeout: 30000, polling: 100});
    let last = await rectangles();
    for (let tries = 0; tries < 10; tries += 1) {
      const next = await rectangles();
      if (difference(last, next) <= 0.5) return next;
      last = next;
    }
    return last;
  }
  async function rectangles() {
    await page.waitForTimeout(400);
    const rows = await graph.evaluate(root => {
      const origin = root.getBoundingClientRect();
      return [...root.querySelectorAll('[role="group"]')].map(node => {
        const box = node.getBoundingClientRect();
        return {name: node.getAttribute('aria-label'), x: box.x - origin.x,
          y: box.y - origin.y, width: box.width, height: box.height};
      }).sort((a, b) => String(a.name).localeCompare(String(b.name)));
    });
    assert.ok(rows.length > 1, 'the viewer exposes painted project rectangles');
    return rows;
  }
  function difference(a, b) {
    if (a.length !== b.length || a.some((row, i) => row.name !== b[i].name)) return Infinity;
    return Math.max(...a.flatMap((row, i) => ['x', 'y', 'width', 'height'].map(key => Math.abs(row[key] - b[i][key]))));
  }

  await use('Fit');
  const fitted = await geometry();
  await use('Zoom in');
  const once = await geometry();
  await use('Fit');
  await geometry();
  await use('Zoom in'); await use('Zoom in');
  const zoomed = await geometry();
  assert.ok(difference(once, zoomed) > 2, 'two quick presses zoom twice');
  assert.ok(difference(fitted, zoomed) > 8, 'Zoom in changes the painted viewport');
  await use('Fit');
  const restored = await geometry();
  assert.ok(difference(fitted, restored) <= 2, 'Fit restores the fitted project rectangles');
  results.push({route: 'zoom-fit', fit_geometry: {fitted, zoomed, restored}});

  const original = await layout.inputValue();
  assert.equal(original, await viewer.getAttribute('data-layout'), 'the picker names the drawn layout');
  await layout.selectOption({label: 'Grid'});
  await attribute('data-layout', 'grid.default');
  await page.waitForTimeout(1500);
  assert.ok(difference(restored, await geometry()) > 8, 'choosing a layout moves the projects');
  // Only the link-pulled layout keeps moving, so only it offers Pause.
  assert.equal(await control('Pause').count() + await control('Resume').count(), 0, 'a still layout offers no Pause');
  await layout.selectOption('free');
  await attribute('data-layout', 'free');
  await attribute('data-paused', 'false');
  await use('Pause');
  await attribute('data-paused', 'true');
  await use('Resume');
  await attribute('data-paused', 'false');
  await layout.selectOption(original);
  await attribute('data-layout', original);
  results.push('layout');

  for (const name of ['Labels', 'Color areas']) {
    const before = await control(name).getAttribute('aria-pressed');
    await use(name);
    assert.notEqual(await control(name).getAttribute('aria-pressed'), before, `${name} toggles`);
    await use(name);
    assert.equal(await control(name).getAttribute('aria-pressed'), before, `${name} toggles back`);
  }
  results.push('labels-areas');
  assert.equal(await viewer.getAttribute('data-host-request-error'), null, 'the viewer accepted every request');

  // Pictures are taken of a graph that has stopped moving.
  if (pauseForCapture) {
    await attribute('data-paused', 'true');
    results.push({capture_state: 'still-layout'});
  }
  return results;
}
