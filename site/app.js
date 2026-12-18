const REPOSITORY = "https://github.com/aliasfoxkde/FireCraft";
const ALLOWED_DOWNLOAD_PREFIX = `${REPOSITORY}/releases/download/`;
const FALLBACK_URL = `${REPOSITORY}/releases/latest`;
const RELEASE_ENDPOINT =
  "https://api.github.com/repos/aliasfoxkde/FireCraft/releases/latest";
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
  Windows:
    '<svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M3 5.5 10.5 4.4v7.1H3zm8.5-1.3L21 2.8v8.7h-9.5zM3 12.5h7.5v7.1L3 18.5zm8.5 0H21v8.7l-9.5-1.4z"/></svg>',
  macOS:
    '<svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M16.5 12.7c0-2.1 1.7-3.1 1.8-3.2-1-1.4-2.5-1.6-3-1.7-1.3-.1-2.5.8-3.1.8-.6 0-1.6-.7-2.7-.7-1.4 0-2.7.8-3.4 2-1.5 2.5-.4 6.2 1 8.3.7 1 1.5 2.1 2.6 2.1 1 0 1.4-.7 2.7-.7 1.3 0 1.6.7 2.7.7 1.1 0 1.8-1 2.5-2 .8-1.1 1.1-2.2 1.1-2.3-.1 0-2.2-.8-2.2-3.3M14.4 6.4c.6-.7 1-1.7.9-2.7-.9 0-1.9.6-2.5 1.3-.5.6-1 1.6-.9 2.6 1 .1 2-.5 2.5-1.2"/></svg>',
  Linux:
    '<svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M12 2.5c-2.3 0-3.8 1.9-3.8 4.4 0 1.1.3 2 .3 2.7-.9 1.3-2.5 3.4-2.5 5.6 0 1.6.7 2.8 1.7 3.4-.4.4-.7.9-.7 1.4 0 .8.9 1.5 2.2 1.5.9 0 1.6-.3 2-.8h1.6c.4.5 1.1.8 2 .8 1.3 0 2.2-.7 2.2-1.5 0-.5-.3-1-.7-1.4 1-.6 1.7-1.8 1.7-3.4 0-2.2-1.6-4.3-2.5-5.6 0-.7.3-1.6.3-2.7 0-2.5-1.5-4.4-3.8-4.4m-1.3 4.2a.7.7 0 1 1 0 1.4.7.7 0 0 1 0-1.4m2.6 0a.7.7 0 1 1 0 1.4.7.7 0 0 1 0-1.4M12 8.7c.9 0 1.8.4 1.8.9s-.9.9-1.8.9-1.8-.4-1.8-.9.9-.9 1.8-.9"/></svg>',
  "Web / WASM":
    '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><path d="M3.2 12h17.6M12 3c-4.5 5.5-4.5 12.5 0 18 4.5-5.5 4.5-12.5 0-18Z"/></svg>',
  CLI: '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="m7.5 9.5 3.5 2.5-3.5 2.5M12.5 14.5H17"/></svg>',
  "Release asset":
    '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="4" y="4" width="16" height="16" rx="2.5"/><path d="M9 9h6v2.5H9z"/></svg>',
};

export function categorizeAsset(name) {
  const n = String(name || "").toLowerCase();
  if (
    n.includes("checksum") ||
    n.includes("sha256") ||
    n.includes("manifest") ||
    n.includes("sbom") ||
    n.includes("provenance") ||
    n.includes("signature") ||
    n.endsWith(".asc") ||
    n.includes("source") ||
    n.includes("-src")
  )
    return null;
  if (n.endsWith(".exe") || n.endsWith(".msi") || n.includes("windows"))
    return "Windows";
  if (n.endsWith(".dmg") || n.includes("macos")) return "macOS";
  if (
    n.endsWith(".appimage") ||
    n.endsWith(".deb") ||
    n.endsWith(".flatpak") ||
    n.endsWith(".rpm") ||
    (n.includes("linux") && !n.includes("cli"))
  )
    return "Linux";
  if (n.includes("cli")) return "CLI";
  if (n.includes("firecraft-web") || n.includes("wasm")) return "Web / WASM";
  return "Release asset";
}

export function selectSafeAssets(release) {
  if (!release || !Array.isArray(release.assets)) return [];
  return release.assets.filter(
    (a) =>
      a &&
      a.state === "uploaded" &&
      typeof a.name === "string" &&
      isTrustedDownloadUrl(a.browser_download_url),
  );
}

function renderDownloadGroup(group, groupAssets) {
  const card = document.createElement("div");
  card.className = "download-card";
  const icon = document.createElement("span");
  icon.className = "download-icon";
  const iconImage = document.createElement("img");
  iconImage.className = "download-icon-img";
  iconImage.alt = "";
  iconImage.src = `data:image/svg+xml;utf8,${encodeURIComponent(GROUP_ICONS[group] || GROUP_ICONS["Release asset"])}`;
  icon.append(iconImage);
  const name = document.createElement("b");
  name.className = "download-name";
  name.textContent =
    group === "Web / WASM"
      ? "Web app (WASM)"
      : group === "CLI"
        ? "Command line"
        : group;
  const list = document.createElement("div");
  list.className = "download-files";
  for (const asset of groupAssets) {
    const link = document.createElement("a");
    link.className = "download-file";
    link.href = asset.browser_download_url;
    link.rel = "noreferrer";
    const file = document.createElement("span");
    file.textContent = asset.name;
    const meta = document.createElement("small");
    meta.textContent = asset.size
      ? `${(asset.size / 1048576).toFixed(1)} MB`
      : "";
    if (!meta.textContent) meta.hidden = true;
    link.append(file, meta);
    list.append(link);
  }
  card.append(icon, name, list);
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
    const systemTheme = window.matchMedia?.("(prefers-color-scheme: light)")
      .matches
      ? "light"
      : "dark";
    root.dataset.colorScheme = theme === "system" ? systemTheme : theme;
    if (themeToggle) {
      const next = nextTheme(theme);
      themeToggle.textContent = `Theme: ${theme === "system" ? "Auto" : theme[0].toUpperCase() + theme.slice(1)}`;
      themeToggle.setAttribute(
        "aria-label",
        `Theme mode ${theme}. Activate to switch to ${next}.`,
      );
      themeToggle.setAttribute("aria-pressed", String(theme !== "system"));
    }
  }
  updateTheme();
  window
    .matchMedia?.("(prefers-color-scheme: light)")
    .addEventListener("change", () => {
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
  const hero = document.querySelector(".hero");
  hero?.addEventListener(
    "pointermove",
    (event) => {
      const bounds = hero.getBoundingClientRect();
      hero.style.setProperty(
        "--pointer-x",
        `${((event.clientX - bounds.left) / bounds.width) * 100}%`,
      );
      hero.style.setProperty(
        "--pointer-y",
        `${((event.clientY - bounds.top) / bounds.height) * 100}%`,
      );
    },
    { passive: true },
  );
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
    }),
  );
  const yearNode = document.querySelector("#year");
  if (yearNode) yearNode.textContent = String(new Date().getFullYear());

  const releaseNode = document.querySelector("#release-version");
  const dateNode = document.querySelector("#release-date");
  const assetsNode = document.querySelector("#download-assets");
  if (!releaseNode || !dateNode || !assetsNode) return;

  async function loadRelease() {
    try {
      const response = await fetch(RELEASE_ENDPOINT, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const release = await response.json();
      const label = release.name || release.tag_name || "Latest release";
      releaseNode.textContent = release.prerelease
        ? `${label} (Prerelease)`
        : label;
      dateNode.textContent = release.published_at
        ? new Date(release.published_at).toLocaleDateString(undefined, {
            year: "numeric",
            month: "long",
            day: "numeric",
          })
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
      meta.textContent =
        "Release API unavailable — use the canonical release page";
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
