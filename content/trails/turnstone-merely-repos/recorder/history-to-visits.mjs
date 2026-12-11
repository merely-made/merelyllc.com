// Turn a Chromium profile's History database into the Turnstone Companion's
// capture delivery ({policy, visits}), through the extension's own code: its
// `visitObservation` (background.js) and capture model (capture-model.js).
// Only what chrome.history.getVisits would return is read.
// Usage: node history-to-visits.mjs <extension dir> <History file> <out.json>
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { DatabaseSync } from "node:sqlite";

const [extDir, historyPath, outPath] = process.argv.slice(2);
const sandbox = { URL, Math, Number, JSON };
sandbox.globalThis = sandbox;
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(path.join(extDir, "capture-model.js"), "utf8"), sandbox);
const background = fs.readFileSync(path.join(extDir, "background.js"), "utf8");
const source = background.match(/function visitObservation\([\s\S]*?\n}\n/)[0];
vm.runInContext(`const SOURCE = "chromium";\n${source}\nglobalThis.visitObservation = visitObservation;`, sandbox);
const model = sandbox.GraphshellCaptureModel;

// chrome.history.TransitionType, by Chromium's core page transition.
const TRANSITIONS = ["link", "typed", "auto_bookmark", "auto_subframe", "manual_subframe",
  "generated", "auto_toplevel", "form_submit", "reload", "keyword", "keyword_generated"];
const WINDOWS_EPOCH_MS = 11644473600000;

const db = new DatabaseSync(historyPath, { readOnly: true });
const rows = db.prepare(`SELECT v.id, v.from_visit, v.transition, v.visit_time / 1000 AS visit_ms, u.url, u.title
  FROM visits v JOIN urls u ON u.id = v.url ORDER BY v.visit_time`).all();
const scope = { product: "chromium", profile: "merelyllc-trail", generation: "merelyllc-trail" };
const visitUrls = {};
for (const row of rows) {
  visitUrls[String(row.id)] = { url: row.url, at_ms: Number(row.visit_ms) - WINDOWS_EPOCH_MS };
}
const observations = rows.map((row) => sandbox.visitObservation(
  { url: row.url, title: row.title || null },
  {
    visitId: String(row.id),
    referringVisitId: String(row.from_visit),
    visitTime: Number(row.visit_ms) - WINDOWS_EPOCH_MS,
    transition: TRANSITIONS[Number(row.transition) & 0xff] ?? "unknown",
    isLocal: true,
  },
  scope,
  visitUrls,
));
const policy = model.normalizePolicy({ ...model.defaultPolicy(), enabled: true });
const sanitized = observations.map((visit) => model.sanitizeVisit(visit, policy)).filter(Boolean);
const { queue, refused } = model.mergeQueue([], sanitized);
if (refused.length) throw new Error(`capture model refused ${refused.length} visits`);
fs.writeFileSync(outPath, JSON.stringify({ policy, visits: queue }, null, 2) + "\n");
console.error(`${rows.length} history visits, ${queue.length} queued`);
