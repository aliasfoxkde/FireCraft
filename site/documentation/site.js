const THEMES = ["system", "dark", "light"];
const themeToggle = document.querySelector("[data-theme-toggle]");
let theme = "system";
try {
  const saved = localStorage.getItem("firecraft-site-theme");
  if (THEMES.includes(saved)) theme = saved;
} catch {
  // Ignore storage errors.
}
function applyTheme() {
  const root = document.documentElement;
  root.dataset.theme = theme;
  const sys = window.matchMedia?.("(prefers-color-scheme: light)").matches ? "light" : "dark";
  root.dataset.colorScheme = theme === "system" ? sys : theme;
  if (themeToggle) {
    themeToggle.textContent = `Theme: ${theme === "system" ? "Auto" : theme[0].toUpperCase() + theme.slice(1)}`;
    themeToggle.setAttribute("aria-pressed", String(theme !== "system"));
  }
}
applyTheme();
window.matchMedia?.("(prefers-color-scheme: light)").addEventListener("change", () => {
  if (theme === "system") applyTheme();
});
themeToggle?.addEventListener("click", () => {
  theme = THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length];
  applyTheme();
  try {
    localStorage.setItem("firecraft-site-theme", theme);
  } catch {
    // Ignore storage errors.
  }
});

const catalogPath = new URL("catalog.json", import.meta.url);
const contentRoot = new URL("content/", import.meta.url);
const repository = "https://github.com/aliasfoxkde/FireCraft";
const sectionOrder = [
  "Tutorials",
  "Feature guides",
  "Extensions",
  "Product",
  "Reference",
  "Engineering",
  "Roadmaps and plans",
  "Project governance",
];

const featuredGuides = [
  {
    source: "docs/tutorials/getting-started.md",
    kind: "First steps",
    description: "Get oriented in the workspace, create a document, and explore docked and floating panels with screenshots.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><path d="M12 58h48M17 52l14-34h10l14 34M25 52l11-27 11 27M29 42h16"/><circle cx="36" cy="16" r="3"/></svg>',
  },
  {
    source: "docs/features/textures-and-styles.md",
    kind: "Textures & filters",
    description: "Use Object/Global fill textures, geometric Solid Shadows, Drop Shadows, Smart Shapes, and live Styles.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><rect x="14" y="16" width="32" height="32"/><rect x="26" y="28" width="32" height="28" opacity=".6"/><path d="M14 26h32M14 36h32"/></svg>',
  },
  {
    source: "docs/features/animation-studio.md",
    kind: "Motion & timeline",
    description: "Animate states with the floating Animation Studio filmstrip, easing curves, onion skinning, and GIF/MP4 export.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><rect x="10" y="18" width="52" height="36" rx="2"/><path d="M30 28l16 8-16 8z"/><path d="M18 58h36"/></svg>',
  },
  {
    source: "docs/features/extensions-and-marketplace.md",
    kind: "Extensions",
    description: "Browse working bundled entries and roadmap previews. Schema v1 manifests describe metadata only; they do not load executable code.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><path d="M18 32h10v-8a6 6 0 1 1 12 0v8h12v12h-8a6 6 0 1 0 0 12h8v6H18V32Z"/></svg>',
  },
  {
    source: "docs/extensions/README.md",
    kind: "Creative extension roadmap",
    description: "Review seven opt-in proposals with bounded MVPs, dependencies and acceptance criteria.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><path d="M12 18h48v36H12zM24 30h24M24 39h16M24 47h10"/></svg>',
  },
  {
    source: "docs/tutorials/drawing-and-editing.md",
    kind: "Make and edit",
    description: "Follow the drawing guide for shapes, bitmap marks, brush presets, and cubic Bézier paths.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><path d="m17 53 5-15 28-28 12 12-28 28-15 5ZM22 38l12 12M46 18l12 12M14 60h44"/><circle cx="50" cy="22" r="2"/></svg>',
  },
  {
    source: "docs/features/desktop-portable-and-web.md",
    kind: "Desktop & web",
    description: "Windows x64 MSI, portable FireCraft-Data/ USB mode, tablet WebGL2 support, and mobile canvas defaults.",
    icon: '<svg viewBox="0 0 72 72" aria-hidden="true"><rect x="12" y="16" width="48" height="32" rx="2"/><path d="M26 56h20M36 48v8"/></svg>',
  },
];

const stage = document.querySelector("#slide-stage");
const dots = document.querySelector("#slide-dots");
const count = document.querySelector("#slide-count");
const carousel = document.querySelector("#featured-carousel");
const lightbox = document.querySelector("#lightbox");
const lightboxImg = document.querySelector("#lightbox-img");
const lightboxCaption = document.querySelector("#lightbox-caption");

let activeSlide = 0;
let pages = [];
let pageBySource = new Map();
let pageByRoute = new Map();

function renderSlide() {
  const slide = featuredGuides[activeSlide];
  const page = pageBySource.get(slide.source);
  if (!page) return;
  const section = document.createElement("section");
  section.className = "slide";
  section.setAttribute("aria-roledescription", "slide");
  section.setAttribute("aria-label", `${activeSlide + 1} of ${featuredGuides.length}`);

  const symbol = document.createElement("div");
  symbol.className = "slide-symbol";
  const parsedIcon = new DOMParser().parseFromString(slide.icon, "image/svg+xml").documentElement;
  if (parsedIcon && parsedIcon.nodeName.toLowerCase() === "svg") {
    symbol.append(document.importNode(parsedIcon, true));
  }

  const copy = document.createElement("div");
  copy.className = "slide-copy";
  const kind = document.createElement("p");
  kind.className = "slide-kind";
  kind.textContent = slide.kind;
  const title = document.createElement("h3");
  title.textContent = page.title;
  const desc = document.createElement("p");
  desc.textContent = slide.description;
  copy.append(kind, title, desc);

  const link = document.createElement("a");
  link.className = "slide-link";
  link.href = `#doc=${encodeURIComponent(page.source)}`;
  link.dataset.doc = page.source;
  link.textContent = "Open this guide →";

  section.append(symbol, copy, link);
  stage.replaceChildren(section);
  [...dots.children].forEach((dot, index) => dot.setAttribute("aria-current", String(index === activeSlide)));
  count.textContent = `${String(activeSlide + 1).padStart(2, "0")} / ${String(featuredGuides.length).padStart(2, "0")}`;
}

function createCarouselControls() {
  featuredGuides.forEach((slide, index) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "slide-dot";
    button.setAttribute("aria-label", `Show featured guide ${index + 1}: ${slide.kind}`);
    button.setAttribute("aria-current", String(index === activeSlide));
    button.addEventListener("click", () => { activeSlide = index; renderSlide(); });
    dots.append(button);
  });
}

function changeSlide(direction) {
  activeSlide = (activeSlide + direction + featuredGuides.length) % featuredGuides.length;
  renderSlide();
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (character) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  })[character]);
}

function renderNavigation(query = "") {
  const normalized = query.trim().toLocaleLowerCase();
  const matches = pages.filter((page) => {
    const haystack = `${page.title} ${page.excerpt} ${page.source} ${page.section} ${page.search}`.toLocaleLowerCase();
    return normalized.split(/\s+/).filter(Boolean).every((token) => haystack.includes(token));
  });
  const groups = new Map();
  for (const page of matches) {
    if (!groups.has(page.section)) groups.set(page.section, []);
    groups.get(page.section).push(page);
  }

  const nav = document.querySelector("#doc-navigation");
  nav.replaceChildren();
  const orderedGroups = [...groups].sort((left, right) => {
    const li = sectionOrder.indexOf(left[0]);
    const ri = sectionOrder.indexOf(right[0]);
    return (li === -1 ? 999 : li) - (ri === -1 ? 999 : ri);
  });
  for (const [section, sectionPages] of orderedGroups) {
    const group = document.createElement("section");
    group.className = "nav-section";
    const heading = document.createElement("h3");
    heading.textContent = section;
    const list = document.createElement("ul");
    for (const page of sectionPages) {
      const item = document.createElement("li");
      const link = document.createElement("a");
      link.href = `#doc=${encodeURIComponent(page.source)}`;
      link.dataset.doc = page.source;
      link.textContent = page.title;
      link.title = page.excerpt;
      item.append(link);
      list.append(item);
    }
    group.append(heading, list);
    nav.append(group);
  }
  document.querySelector("#empty-search").hidden = matches.length > 0;
  document.querySelector("#page-total").textContent = `${matches.length} pages`;
  updateCurrentLink();
}

function updateCurrentLink() {
  const selected = new URLSearchParams(location.hash.slice(1)).get("doc");
  const current = pageBySource.get(selected) ?? pageByRoute.get(selected);
  document.querySelectorAll("[data-doc]").forEach((link) => {
    if (link.closest("#doc-navigation")) {
      if (current && link.dataset.doc === current.source) link.setAttribute("aria-current", "page");
      else link.removeAttribute("aria-current");
    }
  });
}

async function openPage(value, { updateHistory = false, section = null } = {}) {
  const page = pageBySource.get(value) ?? pageByRoute.get(value);
  if (!page) return;
  if (updateHistory) {
    const targetHash = `#doc=${encodeURIComponent(page.source)}${section ? `&section=${encodeURIComponent(section)}` : ""}`;
    history.pushState(null, "", targetHash);
  }
  updateCurrentLink();

  const articleContent = document.querySelector("#article-content");
  const loading = document.querySelector("#article-loading");
  const error = document.querySelector("#article-error");
  const heading = document.querySelector("#article-title");
  const source = document.querySelector("#article-source");
  document.querySelector("#article-section").textContent = page.section;
  heading.textContent = page.title;
  source.textContent = "Source Markdown ↗";
  source.href = `${repository}/blob/main/${page.source}`;
  source.title = `Open ${page.source} on GitHub`;
  articleContent.replaceChildren();
  articleContent.hidden = true;
  error.hidden = true;
  loading.hidden = false;
  try {
    const safeRoute = String(page.route || "");
    if (!/^[a-z0-9/_-]+\.html$/i.test(safeRoute) || safeRoute.includes("..")) {
      throw new Error("Invalid documentation route");
    }
    const response = await fetch(`./content/${safeRoute}`);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const parsedDoc = new DOMParser().parseFromString(await response.text(), "text/html");
    articleContent.replaceChildren(...parsedDoc.body.childNodes);
    articleContent.hidden = false;
    if (section) {
      const target = [...articleContent.querySelectorAll("[id]")].find((element) => element.id === section);
      target?.scrollIntoView({ block: "start", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
    } else {
      document.querySelector("#article").scrollIntoView({ block: "start", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
    }
    document.title = `${page.title} · FireCraft Documentation`;
  } catch {
    error.hidden = false;
    const sourceLink = document.createElement("a");
    sourceLink.href = `${repository}/blob/main/${page.source}`;
    sourceLink.target = "_blank";
    sourceLink.rel = "noopener noreferrer";
    sourceLink.textContent = "Open the source page on GitHub.";
    error.append(" ", sourceLink);
  } finally {
    loading.hidden = true;
  }
}

function closeLightbox() {
  lightbox.hidden = true;
  lightboxImg.src = "";
}

document.querySelector("#previous-slide").addEventListener("click", () => changeSlide(-1));
document.querySelector("#next-slide").addEventListener("click", () => changeSlide(1));
carousel.addEventListener("keydown", (event) => {
  if (event.key === "ArrowLeft") { event.preventDefault(); changeSlide(-1); }
  if (event.key === "ArrowRight") { event.preventDefault(); changeSlide(1); }
});
document.querySelector("#doc-search").addEventListener("input", (event) => renderNavigation(event.currentTarget.value));
document.querySelector("#lightbox-close").addEventListener("click", closeLightbox);
lightbox.addEventListener("click", (event) => {
  if (event.target === lightbox) closeLightbox();
});
document.addEventListener("click", (event) => {
  const img = event.target.closest(".doc-figure img, .shot-card img");
  if (img) {
    lightboxImg.src = img.currentSrc || img.src;
    lightboxImg.alt = img.alt;
    lightboxCaption.textContent = img.alt;
    lightbox.hidden = false;
    return;
  }
  const link = event.target.closest("a[data-doc], a[href^='#doc=']");
  if (!link) return;
  event.preventDefault();
  const selected = link.dataset.doc ?? new URLSearchParams(link.hash.slice(1)).get("doc");
  const section = new URLSearchParams(link.hash.slice(1)).get("section");
  openPage(selected, { updateHistory: true, section });
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && !lightbox.hidden) {
    closeLightbox();
    return;
  }
  if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey) return;
  const target = event.target;
  if (target instanceof HTMLElement && (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))) return;
  event.preventDefault();
  document.querySelector("#doc-search").focus();
});
window.addEventListener("hashchange", () => {
  const params = new URLSearchParams(location.hash.slice(1));
  const selected = params.get("doc");
  if (selected) openPage(selected, { section: params.get("section") });
});
window.addEventListener("popstate", () => {
  const params = new URLSearchParams(location.hash.slice(1));
  const selected = params.get("doc");
  if (selected) openPage(selected, { section: params.get("section") });
});

try {
  const response = await fetch(catalogPath);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  pages = await response.json();
  pageBySource = new Map(pages.map((page) => [page.source, page]));
  pageByRoute = new Map(pages.map((page) => [page.route, page]));
  createCarouselControls();
  renderNavigation();
  renderSlide();
  const selected = new URLSearchParams(location.hash.slice(1)).get("doc");
  if (selected) openPage(selected, { section: new URLSearchParams(location.hash.slice(1)).get("section") });
} catch (error) {
  document.querySelector("#article-error").hidden = false;
  document.querySelector("#article-error").textContent = `The documentation index could not load (${error.message}). Refresh the page or open the repository source.`;
}
