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
  Windows: '<svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M3 5.5 10.5 4.5v7H3zM11.5 4 21 3v8.5h-9.5zM3 12.5h7.5v7L3 18.5zM11.5 12.5H21V21l-9.5-1.25z"/></svg>',
  macOS: '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7"><rect x="3.5" y="4.5" width="17" height="11" rx="1.6"/><path d="M2.5 19.5h19"/></svg>',
  Linux: '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="m7 9 3.5 3-3.5 3M12.5 15.5H17"/></svg>',
  "Web / WASM": '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c-5 5.5-5 11.5 0 17 5-5.5 5-11.5 0-17Z"/></svg>',
  CLI: '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7"><circle cx="12" cy="12" r="8.5"/><path d="m8.5 9.5 3 2.5-3 2.5M13 14.5h4"/></svg>',
  "Release asset": '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7"><rect x="4" y="4" width="16" height="16" rx="2.5"/><path d="M9 9h6v2.5H9z"/></svg>',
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
  name.textContent = group === "Web / WASM" ? "Web app (WASM)" : group === "CLI" ? "Command line" : group;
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
    meta.textContent = asset.size ? `${(asset.size / 1048576).toFixed(1)} MB` : "";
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
  const hero = document.querySelector(".hero");
  hero?.addEventListener("pointermove", (event) => {
    const bounds = hero.getBoundingClientRect();
    hero.style.setProperty("--pointer-x", `${((event.clientX - bounds.left) / bounds.width) * 100}%`);
    hero.style.setProperty("--pointer-y", `${((event.clientY - bounds.top) / bounds.height) * 100}%`);
  }, { passive: true });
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
