const REPOSITORY = "https://github.com/aliasfoxkde/FireCraft";
const ALLOWED_DOWNLOAD_PREFIX = `${REPOSITORY}/releases/download/`;
const FALLBACK_URL = `${REPOSITORY}/releases/latest`;
const RELEASE_ENDPOINT = "https://api.github.com/repos/aliasfoxkde/FireCraft/releases/latest";
const THEMES = ["system", "dark", "light"];

export function nextTheme(theme) {
  const index = THEMES.indexOf(theme);
  return THEMES[(index + 1) % THEMES.length];
}

export function isTrustedDownloadUrl(url) {
  return typeof url === "string" && url.startsWith(ALLOWED_DOWNLOAD_PREFIX);
}

export const GROUP_ORDER = ["Windows", "macOS", "Linux", "Web / WASM", "CLI"];

export const GROUP_ICONS = {
  Windows: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M3 5.5 10.5 4.4v7.1H3zm8.5-1.3L21 2.8v8.7h-9.5zM3 12.5h7.5v7.1L3 18.5zm8.5 0H21v8.7l-9.5-1.4z"/></svg>',
  macOS: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M16.5 12.7c0-2.1 1.7-3.1 1.8-3.2-1-1.4-2.5-1.6-3-1.7-1.3-.1-2.5.8-3.1.8-.6 0-1.6-.7-2.7-.7-1.4 0-2.7.8-3.4 2-1.5 2.5-.4 6.2 1 8.3.7 1 1.5 2.1 2.6 2.1 1 0 1.4-.7 2.7-.7 1.3 0 1.6.7 2.7.7 1.1 0 1.8-1 2.5-2 .8-1.1 1.1-2.2 1.1-2.3-.1 0-2.2-.8-2.2-3.3M14.4 6.4c.6-.7 1-1.7.9-2.7-.9 0-1.9.6-2.5 1.3-.5.6-1 1.6-.9 2.6 1 .1 2-.5 2.5-1.2"/></svg>',
  Linux: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M12 2.5c-2.3 0-3.8 1.9-3.8 4.4 0 1.1.3 2 .3 2.7-.9 1.3-2.5 3.4-2.5 5.6 0 1.6.7 2.8 1.7 3.4-.4.4-.7.9-.7 1.4 0 .8.9 1.5 2.2 1.5.9 0 1.6-.3 2-.8h1.6c.4.5 1.1.8 2 .8 1.3 0 2.2-.7 2.2-1.5 0-.5-.3-1-.7-1.4 1-.6 1.7-1.8 1.7-3.4 0-2.2-1.6-4.3-2.5-5.6 0-.7.3-1.6.3-2.7 0-2.5-1.5-4.4-3.8-4.4m-1.3 4.2a.7.7 0 1 1 0 1.4.7.7 0 0 1 0-1.4m2.6 0a.7.7 0 1 1 0 1.4.7.7 0 0 1 0-1.4M12 8.7c.9 0 1.8.4 1.8.9s-.9.9-1.8.9-1.8-.4-1.8-.9.9-.9 1.8-.9"/></svg>',
  "Web / WASM": '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><path d="M3.2 12h17.6M12 3c-4.5 5.5-4.5 12.5 0 18 4.5-5.5 4.5-12.5 0-18Z"/></svg>',
  CLI: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="m7.5 9.5 3.5 2.5-3.5 2.5M12.5 14.5H17"/></svg>',
  "Release asset": '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="4" y="4" width="16" height="16" rx="2.5"/><path d="M9 9h6v2.5H9z"/></svg>',
};

const GROUP_META = {
  Windows: { title: "Windows", subtitle: "Desktop installer & archive" },
  macOS: { title: "macOS", subtitle: "Universal / Apple Silicon" },
  Linux: { title: "Linux", subtitle: "AppImage, Debian & packages" },
  "Web / WASM": { title: "Web app (WASM)", subtitle: "Self-hostable browser bundle" },
  CLI: { title: "Command line", subtitle: "Automation & headless tools" },
  "Release asset": { title: "Release asset", subtitle: "Published download package" },
};

export function categorizeAsset(name) {
  const n = String(name || "").toLowerCase();
  if (n.includes("checksum") || n.includes("sha256") || n.includes("manifest") || n.includes("sbom") || n.includes("provenance") || n.includes("signature") || n.endsWith(".asc") || n.includes("source") || n.includes("-src")) return null;
  if (n.endsWith(".exe") || n.endsWith(".msi") || n.includes("windows")) return "Windows";
  if (n.endsWith(".dmg") || n.includes("macos")) return "macOS";
  if (n.endsWith(".appimage") || n.endsWith(".deb") || n.endsWith(".flatpak") || n.endsWith(".rpm") || (n.includes("linux") && !n.includes("cli"))) return "Linux";
  if (n.includes("cli")) return "CLI";
  if (n.includes("firecraft-web") || n.includes("wasm")) return "Web / WASM";
  return "Release asset";
}

export function selectSafeAssets(release) {
  if (!release || !Array.isArray(release.assets)) return [];
  return release.assets.filter(
    (a) => a && a.state === "uploaded" && typeof a.name === "string" && isTrustedDownloadUrl(a.browser_download_url)
  );
}

function createPlatformIcon(group) {
  const icon = document.createElement("span");
  icon.className = "download-icon";
  const markup = GROUP_ICONS[group] || GROUP_ICONS["Release asset"];
  if (typeof DOMParser !== "undefined") {
    const parsed = new DOMParser().parseFromString(markup, "image/svg+xml");
    const svg = parsed.documentElement;
    if (svg && svg.nodeName.toLowerCase() === "svg") {
      icon.append(document.importNode(svg, true));
      return icon;
    }
  }
  const iconImage = document.createElement("img");
  iconImage.className = "download-icon-img";
  iconImage.alt = "";
  iconImage.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(markup)}`;
  icon.append(iconImage);
  return icon;
}

function attachCardSpotlight(card) {
  if (!card || card.dataset.spotlightReady) return;
  card.dataset.spotlightReady = "1";
  card.addEventListener("pointermove", (event) => {
    const rect = card.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    const x = event.clientX - rect.left;
    const y = event.clientY - rect.top;
    card.style.setProperty("--mx", `${x}px`);
    card.style.setProperty("--my", `${y}px`);
    if (card.classList.contains("screenshot-frame")) {
      const rx = ((y / rect.height) - 0.5) * -5;
      const ry = ((x / rect.width) - 0.5) * 5;
      card.style.setProperty("--tilt-x", `${rx.toFixed(2)}deg`);
      card.style.setProperty("--tilt-y", `${ry.toFixed(2)}deg`);
    }
  }, { passive: true });
  card.addEventListener("pointerleave", () => {
    card.style.removeProperty("--tilt-x");
    card.style.removeProperty("--tilt-y");
  }, { passive: true });
}

function renderDownloadGroup(group, groupAssets) {
  const meta = GROUP_META[group] || GROUP_META["Release asset"];
  const card = document.createElement("article");
  card.className = "download-card";
  const head = document.createElement("div");
  head.className = "download-head";
  const icon = createPlatformIcon(group);
  const titleWrap = document.createElement("div");
  titleWrap.className = "download-title-wrap";
  const name = document.createElement("b");
  name.className = "download-name";
  name.textContent = meta.title;
  const sub = document.createElement("span");
  sub.className = "download-subtitle";
  sub.textContent = meta.subtitle;
  titleWrap.append(name, sub);
  const badge = document.createElement("span");
  badge.className = "download-count";
  badge.textContent = `${groupAssets.length} ${groupAssets.length === 1 ? "file" : "files"}`;
  head.append(icon, titleWrap, badge);

  const list = document.createElement("div");
  list.className = "download-files";
  for (const asset of groupAssets) {
    const link = document.createElement("a");
    link.className = "download-file";
    link.href = asset.browser_download_url;
    link.rel = "noreferrer";
    const file = document.createElement("span");
    file.textContent = asset.name;
    const right = document.createElement("span");
    right.className = "download-file-meta";
    const size = document.createElement("small");
    size.textContent = asset.size ? `${(asset.size / 1048576).toFixed(1)} MB` : "";
    if (!size.textContent) size.hidden = true;
    const arrow = document.createElement("em");
    arrow.setAttribute("aria-hidden", "true");
    arrow.textContent = "↓";
    right.append(size, arrow);
    link.append(file, right);
    list.append(link);
  }
  card.append(head, list);
  attachCardSpotlight(card);
  return card;
}

function initSite() {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  const themeToggle = document.querySelector("[data-theme-toggle]");
  let theme = "system";
  try {
    const saved = localStorage.getItem("firecraft-site-theme");
    if (THEMES.includes(saved)) theme = saved;
  } catch {
    // Theme selection still works for this page when storage is unavailable.
  }
  function updateTheme() {
    root.dataset.theme = theme;
    const systemTheme = window.matchMedia?.("(prefers-color-scheme: light)").matches ? "light" : "dark";
    root.dataset.colorScheme = theme === "system" ? systemTheme : theme;
    if (themeToggle) {
      const next = nextTheme(theme);
      themeToggle.textContent = `Theme: ${theme === "system" ? "Auto" : theme[0].toUpperCase() + theme.slice(1)}`;
      themeToggle.setAttribute("aria-label", `Theme mode ${theme}. Activate to switch to ${next}.`);
      themeToggle.setAttribute("aria-pressed", String(theme !== "system"));
    }
  }
  updateTheme();
  window.matchMedia?.("(prefers-color-scheme: light)").addEventListener("change", () => {
    if (theme === "system") updateTheme();
  });
  themeToggle?.addEventListener("click", () => {
    theme = nextTheme(theme);
    updateTheme();
    try {
      localStorage.setItem("firecraft-site-theme", theme);
    } catch {
      // Keep the selected mode for the current page session.
    }
  });
  const heroBand = document.querySelector(".hero-band");
  const hero = document.querySelector(".hero");
  const heroTarget = heroBand || hero;
  if (heroTarget) {
    const prefersReduced = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    heroTarget.addEventListener("pointermove", (event) => {
      const bounds = heroTarget.getBoundingClientRect();
      if (!bounds.width || !bounds.height) return;
      const nx = (event.clientX - bounds.left) / bounds.width;
      const ny = (event.clientY - bounds.top) / bounds.height;
      heroTarget.style.setProperty("--pointer-x", `${(nx * 100).toFixed(1)}%`);
      heroTarget.style.setProperty("--pointer-y", `${(ny * 100).toFixed(1)}%`);
      if (!prefersReduced) {
        const dx = (nx - 0.5) * 2;
        const dy = (ny - 0.5) * 2;
        heroTarget.style.setProperty("--px", dx.toFixed(3));
        heroTarget.style.setProperty("--py", dy.toFixed(3));
      }
    }, { passive: true });
    heroTarget.addEventListener("pointerleave", () => {
      heroTarget.style.setProperty("--px", "0");
      heroTarget.style.setProperty("--py", "0");
    }, { passive: true });
  }
  document
    .querySelectorAll(".feature-card, .ai-card, .download-card, .screenshot-frame")
    .forEach(attachCardSpotlight);
  const navToggle = document.querySelector(".nav-toggle");
  const nav = document.querySelector(".nav");
  navToggle?.addEventListener("click", () => {
    const open = navToggle.getAttribute("aria-expanded") !== "true";
    navToggle.setAttribute("aria-expanded", String(open));
    nav?.classList.toggle("open", open);
  });
  nav?.querySelectorAll("a").forEach((a) =>
    a.addEventListener("click", () => {
      nav.classList.remove("open");
      navToggle?.setAttribute("aria-expanded", "false");
    })
  );
  const yearNode = document.querySelector("#year");
  if (yearNode) yearNode.textContent = String(new Date().getFullYear());

  const releaseNode = document.querySelector("#release-version");
  const dateNode = document.querySelector("#release-date");
  const assetsNode = document.querySelector("#download-assets");
  if (!releaseNode || !dateNode || !assetsNode) return;

  async function loadRelease() {
    try {
      const response = await fetch(RELEASE_ENDPOINT, { headers: { Accept: "application/vnd.github+json" } });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const release = await response.json();
      const label = release.name || release.tag_name || "Latest release";
      releaseNode.textContent = release.prerelease ? `${label} (Prerelease)` : label;
      dateNode.textContent = release.published_at
        ? new Date(release.published_at).toLocaleDateString(undefined, { year: "numeric", month: "long", day: "numeric" })
        : "Published GitHub release";
      const rows = selectSafeAssets(release)
        .map((asset) => ({ asset, group: categorizeAsset(asset.name) }))
        .filter((entry) => entry.group);
      if (!rows.length) throw new Error("No verified assets");
      const groups = new Map();
      for (const { asset, group } of rows) {
        if (!groups.has(group)) groups.set(group, []);
        groups.get(group).push(asset);
      }
      assetsNode.replaceChildren();
      const grid = document.createElement("div");
      grid.className = "download-grid";
      for (const group of GROUP_ORDER) {
        const groupAssets = groups.get(group);
        if (!groupAssets || !groupAssets.length) continue;
        grid.append(renderDownloadGroup(group, groupAssets));
      }
      for (const [group, groupAssets] of groups) {
        if (GROUP_ORDER.includes(group)) continue;
        grid.append(renderDownloadGroup(group, groupAssets));
      }
      assetsNode.append(grid);
    } catch {
      releaseNode.textContent = "Published release downloads";
      dateNode.textContent = "Open GitHub to see the latest verified assets.";
      assetsNode.replaceChildren();
      const row = document.createElement("a");
      row.className = "asset-row";
      row.href = FALLBACK_URL;
      const span = document.createElement("span");
      const title = document.createElement("b");
      title.textContent = "Browse GitHub releases";
      const meta = document.createElement("small");
      meta.textContent = "Release API unavailable — use the canonical release page";
      span.append(title, meta);
      const action = document.createElement("strong");
      action.textContent = "View releases ↗";
      row.append(span, action);
      assetsNode.append(row);
    }
  }
  loadRelease();
}

initSite();
