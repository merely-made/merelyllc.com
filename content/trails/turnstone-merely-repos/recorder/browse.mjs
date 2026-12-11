// Browse a real trail through the Merely repositories in Chromium with the
// browser's own history recording the visits and their referrers.
// Usage: [TRAIL_START=url] [TRAIL_PAGES=n] [TRAIL_FANOUT=n] [TRAIL_REPOS=a,b]
//        node browse.mjs <profile dir>
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");
import fs from "node:fs";

const [profileDir] = process.argv.slice(2);
const context = await chromium.launchPersistentContext(profileDir, {
  headless: false,
  executablePath: "/opt/pw-browsers/chromium",
  args: ["--headless=new"],
});
const page = await context.newPage();
const repo = /^https:\/\/github\.com\/merely-made\/([a-z0-9-]+)\/?$/i;
const start = process.env.TRAIL_START ?? "https://github.com/merely-made";
const seen = new Set([start]);
const maxPages = Number(process.env.TRAIL_PAGES ?? 12);
const perPage = Number(process.env.TRAIL_FANOUT ?? 4);
let visited = 1;
// TRAIL_REPOS: a comma-separated list of repository names the trail may enter.
const allowed = process.env.TRAIL_REPOS
  ? new Set(process.env.TRAIL_REPOS.toLowerCase().split(","))
  : null;

async function readmeLinks() {
  const hrefs = await page.$$eval("article.markdown-body a[href]", (as) => as.map((a) => a.href));
  return [...new Set(hrefs.filter((href) => repo.test(href)).map((h) => h.replace(/\/$/, "")))]
    .filter((href) => !allowed || allowed.has(href.match(repo)[1].toLowerCase()));
}

async function follow(href) {
  const link = page.locator(`article.markdown-body a[href="${href}"], article.markdown-body a[href="${href}/"]`).first();
  await link.scrollIntoViewIfNeeded();
  await Promise.all([page.waitForURL((u) => u.href.replace(/\/$/, "") === href, { timeout: 30000 }), link.click()]);
  await page.waitForLoadState("domcontentloaded");
  await page.waitForTimeout(800);
}

await page.goto(start, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(800);
const queue = [start];
while (queue.length && visited < maxPages) {
  const from = queue.shift();
  if (page.url().replace(/\/$/, "") !== from) {
    await page.goto(from, { waitUntil: "domcontentloaded" });
    await page.waitForTimeout(800);
  }
  const links = (await readmeLinks()).filter((h) => h !== from).slice(0, perPage);
  for (const href of links) {
    if (visited >= maxPages) break;
    try {
      await follow(href);
    } catch (error) {
      console.error(`skip ${href}: ${error.message}`);
      continue;
    }
    console.error(`${from} -> ${href}`);
    if (!seen.has(href)) {
      seen.add(href);
      visited += 1;
      queue.push(href);
    }
    await page.goBack({ waitUntil: "domcontentloaded" });
    await page.waitForTimeout(500);
  }
}

await context.close();
console.error(`browsed ${visited} pages; history in ${profileDir}/Default/History`);
