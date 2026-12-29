import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import {
  GROUP_ICONS,
  isTrustedDownloadUrl,
  categorizeAsset,
  selectSafeAssets,
  nextTheme,
} from "../site/app.js";

test("isTrustedDownloadUrl allows only canonical GitHub release downloads", () => {
  assert.equal(
    isTrustedDownloadUrl(
      "https://github.com/aliasfoxkde/FireCraft/releases/download/v0.3.5/firecraft_0.3.5_amd64.deb",
    ),
    true,
  );
  assert.equal(
    isTrustedDownloadUrl(
      "https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/download/v0.3.5/firecraft_0.3.5_amd64.deb",
    ),
    false,
  );
  assert.equal(
    isTrustedDownloadUrl("https://evil.example.com/firecraft.exe"),
    false,
  );
  assert.equal(isTrustedDownloadUrl("javascript:alert(1)"), false);
});

test("categorizeAsset classifies published release assets", () => {
  assert.equal(
    categorizeAsset("firecraft-v0.3.5-windows-x86_64.zip"),
    "Windows",
  );
  assert.equal(
    categorizeAsset("firecraft-v0.3.5-macos-universal.dmg"),
    "macOS",
  );
  assert.equal(
    categorizeAsset("firecraft-v0.3.5-linux-x86_64.AppImage"),
    "Linux",
  );
  assert.equal(categorizeAsset("firecraft-v0.3.5-linux-x86_64.deb"), "Linux");
  assert.equal(
    categorizeAsset("firecraft-v0.3.5-wasm32-web.zip"),
    "Web / WASM",
  );
  assert.equal(categorizeAsset("firecraft-v0.3.5-cli-x86_64"), "CLI");
  assert.equal(categorizeAsset("RELEASE_SHA256.txt"), null);
  assert.equal(categorizeAsset("firecraft-src-v0.3.5.tar.gz"), null);
});

test("selectSafeAssets filters untrusted URLs and non-uploaded assets", () => {
  const safe = selectSafeAssets({
    assets: [
      {
        name: "ok.deb",
        state: "uploaded",
        browser_download_url:
          "https://github.com/aliasfoxkde/FireCraft/releases/download/v0.3.5/ok.deb",
      },
      {
        name: "bad.exe",
        state: "uploaded",
        browser_download_url: "https://evil.example.com/bad.exe",
      },
      {
        name: "draft.zip",
        state: "starter",
        browser_download_url:
          "https://github.com/aliasfoxkde/FireCraft/releases/download/v0.3.5/draft.zip",
      },
    ],
  });
  assert.equal(safe.length, 1);
  assert.equal(safe[0].name, "ok.deb");
});

test("marketing page points to the canonical product, demos, and docs", async () => {
  const html = await readFile(
    new URL("../site/index.html", import.meta.url),
    "utf8",
  );
  const app = await readFile(
    new URL("../site/app.js", import.meta.url),
    "utf8",
  );
  assert.match(
    html,
    /FireCraft.*Open-Source Creative Editor/,
  );
  assert.match(html, /aliasfoxkde\/FireCraft\/releases\/latest/);
  assert.match(html, /Open the app/);
  assert.match(html, /https:\/\/aliasfoxkde\.github\.io\/FireCraft\/app\//);
  assert.match(html, /aliasfoxkde\.github\.io\/FireCraft\/app/);
  assert.match(html, /aliasfoxkde\/FireCraft\/wiki/);
  assert.match(html, /extensions\.html/);
  assert.match(
    app,
    /api\.github\.com\/repos\/aliasfoxkde\/FireCraft\/releases\/latest/,
  );
  assert.doesNotMatch(app, /aliasfoxkde\/FireCraft-CraftAnything-Experiment/);
});

test("extension catalogue lists bundled extensions and community manifest path", async () => {
  const html = await readFile(
    new URL("../site/extensions.html", import.meta.url),
    "utf8",
  );
  assert.match(html, /Catalog Live — 20 listings · 7 roadmap previews/i);
  assert.match(html, /extensions-catalog\.json/);
  assert.match(html, /community\s+manifests/i);
  assert.match(html, /aliasfoxkde\/FireCraft\/issues\/new\/choose/);
  assert.match(html, /docs\/research\/fireworks-extensions\.md/);
  assert.doesNotMatch(html, /\bInstall now\b/i);
});

test("theme toggle cycles through system, dark, and light modes", () => {
  assert.equal(nextTheme("system"), "dark");
  assert.equal(nextTheme("dark"), "light");
  assert.equal(nextTheme("light"), "system");
  assert.match(nextTheme("unknown"), /system/);
});

test("every platform icon is a valid standalone SVG with xmlns", () => {
  for (const [group, svg] of Object.entries(GROUP_ICONS)) {
    assert.match(
      svg,
      /^<svg[^>]*xmlns="http:\/\/www\.w3\.org\/2000\/svg"/,
      `${group} icon must include SVG xmlns so it never renders as a broken image`,
    );
  }
});
