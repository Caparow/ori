// Selectors refer to the real portal and the unmodified prototype, respectively.
import {
  DISCLOSURE_GLYPH_SIZE, GROUP_HEAD_LINE, GUIDE_CADENCE, GUIDE_TOP_OFFSET, HAIRLINE, NARROW_INDENT_LEVELS, PHONE_CELL_TALL,
  PHONE_ROW_SINGLE_LINE, PHONE_ROW_STACK, PHONE_SIDE_TALL, RESOLVE_COLOUR_SOURCE, ROW_COLUMN_GAP, TOKEN_PX_SOURCE,
  TOUCH_VIEWPORT_WIDTH, TREE_NARROW_WIDTH, TREE_PHONE_WIDTH,
} from "./design.mjs";

const TREE_CONSTANTS = Object.freeze({
  narrowWidth: TREE_NARROW_WIDTH, phoneWidth: TREE_PHONE_WIDTH, narrowIndentLevels: NARROW_INDENT_LEVELS, hairline: HAIRLINE,
  columnGap: ROW_COLUMN_GAP, guideTopOffset: GUIDE_TOP_OFFSET, guideCadence: GUIDE_CADENCE, groupHeadLine: GROUP_HEAD_LINE,
  disclosureGlyph: DISCLOSURE_GLYPH_SIZE, phoneRowStack: PHONE_ROW_STACK, phoneRowSingle: PHONE_ROW_SINGLE_LINE,
  phoneCellTall: PHONE_CELL_TALL, phoneSideTall: PHONE_SIDE_TALL, touchViewportWidth: TOUCH_VIEWPORT_WIDTH,
});
const chrome = {
  bar: ["#top", ".proto-bar"], search: [".search-trigger", "#btn-search"],
  sidebar: ["#sidebar", "#web-sidebar"], project: ["#sidebar .proj", "#web-sidebar [data-open-proj]"],
  daemon: [".daemon", ".side-footer"], mark: [".mark", ".proj-mark"],
};
const project = {
  projectPath: [".project-head .project-path", ".page-sub .mono"],
  tabs: [".project-tabs", ".tab-strip"], active: [".project-tabs [aria-selected=true]", ".tab-bar .active"],
  create: ["#project-new-task", ".tab-bar-action"],
};
const unavailable = {
  needsUnavailable: ["#view .needs-unavailable .unavailable-projects", "#web-main .needs-unavailable .unavailable-projects"],
  sideUnavailable: ["#sidebar .side-unavailable .unavailable-projects", "#web-sidebar .side-unavailable .unavailable-projects"],
};
const assignee = [
  "#view [data-view=needs] [data-group=in-progress] .qrow [data-assignee]",
  "xpath=//*[@id='web-main']//section[.//h2[starts-with(normalize-space(),'In progress')]]//*[@data-assignee]",
];
const revision = [
  "xpath=//*[@id='view']//*[contains(@class,'timeline-event')]//details[@open]//dt[normalize-space()='Revision']/following-sibling::dd[1]",
  "xpath=//*[@id='web-main']//dl[contains(@class,'tl-meta-drawer')]//dt[normalize-space()='Revision']/following-sibling::dd[1]",
];
const rail = { rail: ["aside.rail", ".rail-stack"], recent: [".rail-sec", ".rail-box"] };
const decisions = { row: [".dcard", ".dec-card"], option: [".opts [data-option='1']", ".dec-opt-btn"] };
/** Expression evaluated in the page that returns the tree layout problems; it carries the constants of design.mjs with it. */
export const TREE_PROBLEMS_SOURCE = "(()=>{" + RESOLVE_COLOUR_SOURCE + TOKEN_PX_SOURCE + "return (" + treeProblemsIn + ")(" +
  JSON.stringify(TREE_CONSTANTS) + ",resolveColour,tokenPx);})()";

function treeProblemsIn(C, resolveColour, tokenPx) {
  const problems = [];
  const colours = { separator: "var(--tree-sep)", head: "var(--tree-head)", boundary: "var(--line)" };
  const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const rgb = (css) => {
    canvas.clearRect(0, 0, 1, 1);
    canvas.fillStyle = "#000";
    canvas.fillStyle = css;
    canvas.fillRect(0, 0, 1, 1);
    return [...canvas.getImageData(0, 0, 1, 1).data].slice(0, 3);
  };
  const colourIs = (css, token) => { const expected = rgb(resolveColour(token)); return rgb(css).every((value, index) => Math.abs(value - expected[index]) <= 1); };
  const near = (a, b) => Math.abs(a - b) <= 1;
  for (const group of document.querySelectorAll("#view .tree-rows")) {
    const leading = tokenPx(group, "--leading"), step = tokenPx(group, "--step"), rowPad = tokenPx(group, "--row-pad");
    const lineHeight = tokenPx(group, "--line-height"), discColumn = tokenPx(group, "--disc-column");
    const touch = tokenPx(group, "--ctrl-h-touch"), dotSize = tokenPx(group, "--dot-size");
    const rows = [...group.querySelectorAll("[role=treeitem]:not([hidden])")];
    const guides = [...group.querySelectorAll(".guide")].filter((guide) => guide.getBoundingClientRect().width > 0)
      .map((guide) => guide.getBoundingClientRect());
    for (const [index, row] of rows.entries()) {
      const task = row.dataset.taskId;
      const rect = row.getBoundingClientRect();
      const disc = row.querySelector(".disc").getBoundingClientRect();
      const id = row.querySelector(".id").getBoundingClientRect();
      const title = row.querySelector(".title").getBoundingClientRect();
      const status = row.querySelector(".chip").getBoundingClientRect();
      const side = row.querySelector(".row-secondary").getBoundingClientRect();
      const dot = row.querySelector(".flow-dot");
      const info = row.querySelector(".flow-info");
      const depth = Number(row.ariaLevel) - 1;
      const width = group.closest(".tree-panel, .workspace-tasks-panel").clientWidth;
      const limit = width <= C.narrowWidth ? C.narrowIndentLevels : Math.floor(width / (2 * step));
      const check = (ok, what) => { if (!ok) problems.push({ task, width, depth, what }); };
      const markerSpace = tokenPx(row, "--marker-space"), minTitle = tokenPx(row, "--min-title");
      check(near(disc.left - rect.left, leading + step * Math.min(depth, limit)), "disclosure");
      check(near(id.left - disc.left, discColumn), "ID offset");
      check(getComputedStyle(row).borderTopWidth === "0px", "border");
      check(!row.querySelector(".tree-project"), "no project label in row");
      const bar = getComputedStyle(row, "::after");
      if (index === rows.length - 1 || row.matches(":focus-visible")) {
        check(bar.display === "none" && row.matches("[data-last]") === (index === rows.length - 1), "no separator on last or focused row");
      } else {
        const left = rect.left + parseFloat(bar.left);
        check(bar.content !== "none" && bar.display !== "none" && parseFloat(bar.height) === C.hairline &&
          colourIs(bar.backgroundColor, colours.separator) && bar.pointerEvents === "none", "separator");
        check(near(left, id.left) && near(left + parseFloat(bar.width), rect.right) && parseFloat(bar.bottom) === 0, "separator edges");
        check(guides.every((guide) => guide.bottom <= rect.top || guide.top >= rect.bottom || left + 1 >= guide.right), "separator clear of guides");
      }
      check(row.querySelectorAll(".flow-dot").length === 1 && !row.querySelector(".fstate"), "unique marker");
      if (width <= C.phoneWidth) {
        const after = getComputedStyle(info, "::after");
        check(near(info.getBoundingClientRect().width, markerSpace) && parseFloat(after.width) >= touch && parseFloat(after.height) >= touch, "phone flow target");
        const cell = row.querySelector(".cell").getBoundingClientRect();
        check(near(rect.height, cell.height + side.height + C.phoneRowStack) &&
          (cell.height > C.phoneCellTall || side.height > C.phoneSideTall || near(rect.height, C.phoneRowSingle)), "phone row height " + rect.height);
      }
      if (dot) {
        const marker = dot.getBoundingClientRect();
        check(near(marker.left - id.right, C.columnGap) && (title.top > marker.bottom || near(title.left - marker.right, C.columnGap)), "dot gaps");
        check(marker.left >= id.right && marker.right <= title.left + 1 || marker.bottom <= title.top + 1, "marker order");
        check(near(marker.top + dotSize / 2, id.top+id.height/2) && info.ariaLabel && info.ariaLabel === row.getAttribute("aria-description"), "marker state");
      }
      if (width > C.phoneWidth) {
        check(near(rect.right - status.right, leading), "status edge");
        const required = id.right - rect.left + markerSpace + minTitle + C.columnGap + side.width + leading;
        const wrapped = side.top >= rect.top + rowPad + lineHeight - 1;
        if (required <= rect.width - 1) {
          check(side.top < title.bottom && rect.height <= Math.max(lineHeight, side.height) + 2 * rowPad + 1, "unnecessary wrap");
        }
        check(!(required >= rect.width + 1) || wrapped, "wrap when the line cannot fit");
      }
      const guide = row.nextElementSibling?.matches(".guide") ? row.nextElementSibling : null;
      const next = rows[index+1];
      const expected = Boolean(next && +next.ariaLevel > +row.ariaLevel && depth < limit);
      const rule = guide?.getBoundingClientRect();
      check(Boolean(rule && rule.width > 0 && rule.height > 0) === expected, "guide presence");
      if (expected && rule) {
        let last = index+1;
        while (last+1 < rows.length && +rows[last+1].ariaLevel > +row.ariaLevel) last++;
        check(near(rule.left+.5,disc.left+disc.width/2) && near(rule.top,disc.top+disc.height/2+C.guideTopOffset), "guide origin");
        check(near(rule.bottom,rows[last].getBoundingClientRect().bottom), "guide end");
        const style = getComputedStyle(guide);
        check(style.pointerEvents === "none" && rule.width === C.hairline && style.opacity > 0 && style.opacity < 1, "dim and inert");
        check(style.backgroundImage.includes("repeating-linear-gradient") && (style.backgroundImage.match(/[\d.]+px/g) ?? []).join(" ") === ["0px", C.guideCadence[0], ...C.guideCadence].join(" "), "cadence");
        const token = row.ariaSelected === "true" ? "--guide-strong" : "--guide";
        check(style.color === resolveColour("var(" + token + ")"), "selection");
      }
    }
  }
  const groups = [...document.querySelectorAll("#view .workspace-task-group")];
  for (const [index, section] of groups.entries()) {
    const head = section.querySelector(".workspace-group-head");
    const panel = section.closest(".workspace-tasks-panel");
    const width = panel.clientWidth;
    const task = section.dataset.project;
    const check = (ok, what) => { if (!ok) problems.push({ task, width, what: "group " + what }); };
    check(head !== null, "header present");
    if (head === null) continue;
    const phone = width <= C.phoneWidth || matchMedia("(max-width: " + C.touchViewportWidth + "px)").matches;
    const band = tokenPx(head, "--head-band"), headLine = C.groupHeadLine;
    const scope = document.createElement("div");
    scope.className = "tree-rows";
    section.append(scope);
    const leading = tokenPx(scope, "--leading"), discColumn = tokenPx(scope, "--disc-column"), touch = tokenPx(scope, "--ctrl-h-touch");
    scope.remove();
    const box = head.getBoundingClientRect();
    const name = head.querySelector("b").getBoundingClientRect();
    const lines = (name.height - (band - headLine)) / headLine;
    check(Math.abs(lines - Math.round(lines)) < .05 && lines >= 1 && near(box.height, band + C.hairline + (Math.round(lines) - 1) * headLine), "height " + box.height + " lines " + lines);
    check(head.scrollWidth <= head.clientWidth + 1, "no horizontal overflow");
    const mark = head.querySelector(".mark").getBoundingClientRect();
    const root = section.querySelector(".tree:not([hidden]) [role=treeitem][aria-level='1'] .id");
    const first = root ? root.getBoundingClientRect().left : section.getBoundingClientRect().left + leading + discColumn;
    check(near(mark.left, first), "mark at the root ID");
    check(near(mark.top + mark.height / 2, box.top + band / 2), "mark on the first line");
    const toggle = head.querySelector("button.disc");
    check(Boolean(toggle) === Boolean(section.querySelector('[role="tree"]')), "group disclosure");
    const glyph = toggle && getComputedStyle(toggle);
    check(!toggle || (glyph.fontSize === C.disclosureGlyph && glyph.fontFamily.includes("Mono")), "disclosure glyph " + C.disclosureGlyph + " mono");
    const link = head.querySelector(".workspace-open-project").getBoundingClientRect();
    if (phone) {
      const after = toggle && getComputedStyle(toggle, "::after");
      check(!toggle || (parseFloat(after.width) >= touch && parseFloat(after.height) >= touch), "disclosure target");
      check(link.height >= touch && link.width >= touch, "Open project target");
    }
    const style = getComputedStyle(head);
    check(colourIs(style.backgroundColor, colours.head), "header fill");
    if (head.matches(":has(+ :not([hidden]))")) {
      check(colourIs(style.borderBottomColor, colours.separator) && parseFloat(style.borderBottomWidth) === C.hairline, "header lower edge");
    }
    if (index > 0) {
      const edge = getComputedStyle(section);
      check(colourIs(edge.borderTopColor, colours.boundary) && parseFloat(edge.borderTopWidth) === C.hairline, "boundary between groups");
    }
  }
  return problems;
}

const tree = {
  filters: [".tree-tools", ".task-toolbar"], row: [".tree:not([hidden]) [role=treeitem]", ".tree-row"],
  id: [".tree:not([hidden]) .rowmain .id", ".tree-row .task-id"], title: [".tree:not([hidden]) .rowmain .title", ".tree-row .row-title"],
  taskFilters: [".tree-tools [data-task-filters][aria-expanded=false]", ".task-toolbar [data-task-filters][aria-expanded=false]"],
};
const expandedTaskFilters = {
  taskFilters: [".tree-tools [data-task-filters][aria-expanded=true]", ".task-toolbar [data-task-filters][aria-expanded=true]"],
  rootsToggle: ["xpath=//*[@id='view']//button[contains(@class,'filter-chip') and (normalize-space()='Roots only' or normalize-space()='Top-level only')]", "#btn-task-roots"],
};
const timeline = { day: [".timeline-day-heading", ".tl-day-head"], row: [".timeline-event", ".tl-item"] };
const TIMELINE_PAGE_SIZE = 50;
const MOCK_TIMELINE_ROWS = Object.freeze({
  timeline: 11, "timeline-logs": 12, "timeline-details": 12, "timeline-range": 12, "project-timeline": 7,
});
const pages = {
  "empty-project": { projectPath: project.projectPath, empty: [".project-empty", ".empty-state"] },
  "calm-unreadable": { error: [".queue .needs-read-errors", "#web-main .banner.error"], needsUnavailable: unavailable.needsUnavailable },
  "project-read-error": { error: [".needs-read-errors", "#web-main .banner.error"], needsUnavailable: unavailable.needsUnavailable },
  "project-unreadable": { callout: [".panel.project-callout", ".panel.project-callout"], actions: [".project-actions", ".project-actions"] },
  "project-unreadable-sibling": { sideUnavailable: unavailable.sideUnavailable },
  calm: { row: [".panel.calm", "#web-main .panel.empty-state"] },
  "needs-selected": { ...decisions, submit: [".dcard .confirm button[type=submit]", ".dec-card [data-dec-submit]"] },
  "needs-kept": { row: [".dcard:has(.decision-answer)", ".dec-card:has([data-dismiss-kept])"], answer: [".decision-answer", ".dec-answer-box"] },
  "timeline-logs": { ...timeline, logs: ['[data-focus="timeline-type:log"]', "[data-tl-cat=log]"] },
  "timeline-details": { ...timeline, details: [".timeline-event details[open] dl", ".tl-meta-drawer"], revision },
  loading: { row: [".loading-queue .metric", ".kpi-card"], placeholder: [".loading-queue .skel-line", ".panel .skeleton"] },
  needs: { ...chrome, ...rail, ...decisions, metric: [".metric", ".kpi-card"], assignee,
    registerButton: ["#sidebar button[aria-label='Register project from the sidebar']", "#web-sidebar [data-open-form=register]"] },
  "decisions-unreadable": { decisionUnavailable: ["#view .decision-unavailable .unavailable-projects", "#web-main .decision-unavailable .unavailable-projects"] },
  "decisions-open": decisions, "decisions-answered": { row: decisions.row, options: [".dcard .answer-options", ".dec-card .answer-options"],
    chosen: [".dcard .answer-options .chosen", ".dec-card .answer-options .chosen"] },
  "decision-reopen-review": { row: decisions.row, form: ["form[data-reopen-review]", "form.dec-reopen-review"] },
  "timeline-range": { ...timeline, period: ["[data-focus=timeline-period]", "#sel-tl-period"], range: [".timeline-range", ".tl-range"] },
  "decisions-matched": decisions, "project-decisions": { ...project, ...decisions },
  timeline, "project-timeline": { ...project, ...timeline },
  "workspace-tasks": { ...tree, head: [".workspace-group-head", ".tree-group-head"] },
  "workspace-tasks-collapsed": { ...tree, head: [".workspace-group-head", ".tree-group-head"] },
  "bulk-all-filters": expandedTaskFilters,
  "bulk-project-filters": expandedTaskFilters,
  "project-tasks": { ...project, ...rail, ...tree },
  "workspace-projects": { row: [".workspace-project-row", ".list-row"],
    segments: ["#view .seg","#web-main .toolbar .seg-group"], note: ["#view .project-unavailable .unavailable-projects", "#web-main .proj-unavailable .unavailable-projects"],
    directory: [".workspace-project-name .id", ".list-row .row-meta"], totals: [".workspace-project-counts", ".list-row .row-side > span:first-child"] },
  "workspace-flows": { row: [".qrow", ".list-row"], budget: [".workspace-flow-budget", ".list-row .row-side > div:first-child"] },
  "project-files": { ...project, columns: [".file-header", ".file-table-head"], row: [".file-row", ".file-row"] },
  sheet: { sidebar: chrome.sidebar },
};

const drawerStates = new Set(["task-work", "task-decisions", "task-files", "task-log", "task-timeline",
  "flow-running", "flow-closed", "flow-paused", "flow-non-root", "flow-waiting", "actions-archived",
  "status-blocked", "status-closed", "decision-dialog", "decision-confirm", "written-answer", "answered-card"]);
const formStates = new Set(["register", "new-task", "add-subtask", "edit-fields", "edit-conflict", "move-warning",
  "archive-warnings", "restore", "link", "remove-link-actions"]);
const menus = new Set(["actions", "decision-reopen"]);
// Dialogs anchored at the top, not centred: the box grows downward while its content loads.
const anchoredStates = new Set(["artifact"]);

export function overlayState(name) {
  return drawerStates.has(name) || formStates.has(name) || menus.has(name) ||
    ["artifact", "commands", "help", "search", "search-results", "search-file-hits", "search-similar-meaning-disabled"].includes(name);
}

function overlaySelectors(name) {
  const host = menus.has(name) ? ".menu:not([hidden])" : "dialog[open]";
  const reference = drawerStates.has(name) ? "#drawer-host" : "#modal-host";
  const sheet = { sheet: [host, reference] };
  const select = (a, b) => [host + " " + a, reference + " " + b];
  if (menus.has(name)) return { ...sheet, first: select("[role=menuitem]", "[data-action-idx]"),
    head: select(".menu-heading", ".modal-head"), list: select(".panel", ".modal-body .panel") };
  if (name.startsWith("search")) return { ...sheet,
    head: select(".dlg-head", ".search-bar-wrap"), facets: select(".search-options", ".search-facets"),
    body: select(".search-results", ".search-results"), foot: select(".search-footer", ".search-foot"),
    ...(name === "search-results" ? { unavailable: select(".search-unavailable", ".search-unavailable") } : {}) };
  const main = { ...sheet, head: select(".dlg-head", ".dlg-head"), body: select(".dlg-body", ".dlg-body") };
  if (name === "remove-link-actions") return main;
  if (name === "artifact") return { ...main, foot: select(".dlg-foot", ".dlg-foot"), facts: select(".facts-grid", ".facts-grid") };
  if (formStates.has(name)) return { ...main, foot: select(".dlg-foot", ".dlg-foot") };
  if (name === "commands") return { ...main, first: select("[role=option]", "[data-pal-idx]") };
  if (name === "help") return main;
  if (["decision-dialog", "decision-confirm", "written-answer", "answered-card"].includes(name))
    return { ...main, card: select(".dcard", ".dec-card"), title: select("h2", "h2"),
      tab: select("[role=tab][aria-selected=true]", ".tab-btn.active") };
  const drawer = { ...main, title: select("h2", "h2"), tab: select("[role=tab][aria-selected=true]", ".tab-btn.active") };
  if (name.startsWith("flow-")) return { ...drawer, summary: select(".flow-summary", ".flow-summary-card"),
    stamp: select(".flow-stamp", ".flow-tl-stamp"), step: select(".flow-step", ".flow-tl-item") };
  if (name === "task-files") return { ...drawer, file: select(".file-row", ".file-row") };
  if (name === "task-work" || name.startsWith("status-")) return { ...drawer, facts: select(".facts-grid", ".facts-grid"),
    status: select("select[name=status]", "#insp-status-sel") };
  if (name === "task-log") return { ...drawer, editor: select(".task-composer textarea", "#inp-log-text") };
  return drawer;
}

function compareOverlay(name, live, mock) {
  const differences = [];
  function check(key, actual, expected) {
    if (Math.abs(actual - expected) > 1) differences.push({ key, actual, expected });
  }
  for (const key of ["x", "width"]) check("sheet." + key, live.sheet[key], mock.sheet[key]);
  if (drawerStates.has(name)) {
    for (const key of ["y", "height"]) check("sheet." + key, live.sheet[key], mock.sheet[key]);
  } else if (anchoredStates.has(name)) check("top", live.sheet.y, mock.sheet.y);
  else check("center", live.sheet.y + live.sheet.height / 2, mock.sheet.y + mock.sheet.height / 2);
  for (const key of ["head","body","foot","summary","facts","step","stamp","file","facets","editor","card"]) {
    if (!mock[key]) continue;
    check(key + ".left", live[key].x - live.sheet.x, mock[key].x - mock.sheet.x);
    if (key !== "editor") check(key + ".width", live[key].width, mock[key].width);
  }
  for (const key of ["title", "tab", "editor"]) {
    if (!mock[key]) continue;
    if (key === "title") check("title.size", parseFloat(live.title.size), parseFloat(mock.title.size));
    else check(key + ".height", live[key].height, mock[key].height);
  }
  for (const key of ["first", "list"]) {
    if (!mock[key]) continue;
    check(key + ".width", live[key].width, mock[key].width);
    check(key + ".left", live[key].x - live.sheet.x, mock[key].x - mock.sheet.x);
    if (key === "first") check(key + ".height", live[key].height, mock[key].height);
  }
  if (menus.has(name)) {
    for (const field of ["padding", "gap"]) {
      if (live.head[field] !== mock.head[field]) differences.push({ key: "head." + field, actual: live.head[field], expected: mock.head[field] });
    }
  }
  for (const key of ["first", "editor", "facets", "stamp"]) {
    if (!mock[key]) continue;
    const fields = key === "stamp" ? ["gap", "padding"] : key === "editor" ? ["padding", "size"] : ["padding"];
    if (key === "facets") fields.push("background");
    for (const field of fields) {
      if (live[key][field] !== mock[key][field]) differences.push({ key: key + "." + field, actual: live[key][field], expected: mock[key][field] });
    }
  }
  if (live.status) {
    for (const field of ["width", "height"]) check("status." + field, live.status[field], mock.status[field]);
  }
  if (menus.has(name) || formStates.has(name) || name === "commands" || name === "help" || name.startsWith("search")) {
    check("head.height", live.head.height, mock.head.height);
  }
  if (live.foot) check("foot.height", live.foot.height, mock.foot.height);
  if (name.startsWith("search") && live.foot.background !== mock.foot.background)
    differences.push({ key: "foot.background", actual: live.foot.background, expected: mock.foot.background });
  if (live.facts && name !== "artifact") check("facts.top", live.facts.y - live.body.y, mock.facts.y - mock.body.y);
  return differences;
}

const bannerPages = new Set(["decisions-open", "decisions-answered", "decisions-matched",
  "timeline", "timeline-logs", "timeline-details", "timeline-range"]);
const BANNER_SENTENCE = " could not be read: permission denied opening /Users/alex/work/legacy-sync/.ori/ledger.db. " +
  "Check the project folder and restore access, or restore the .ori folder and its ledger from a consistent backup, then retry. " +
  "Its tasks and decisions are missing here.";

// Different causes wrap differently. Measure the rows below the banner with the same sentence on both sides.
function measureWithBanner(measure, sentence) {
  const banners = document.querySelectorAll(".readerr:not(.readerr-toggle):not(.search-read-error)");
  if (banners.length !== 1) throw new Error("Expected one read error banner");
  const retries = banners[0].querySelectorAll("button");
  if (retries.length !== 1 || retries[0].innerText !== "Retry" || !retries[0].checkVisibility() || retries[0].disabled)
    throw new Error("Expected one Retry button");
  const original = banners[0].firstElementChild;
  if (!original || !original.firstElementChild)
    return { ...measure(), bannerLabel: { missing: ".readerr > :first-child > :first-child" } };
  const text = original.cloneNode(false), name = original.firstElementChild.cloneNode(false);
  name.textContent = "legacy-sync";
  text.append(name, document.createTextNode(sentence));
  original.replaceWith(text);
  try {
    const range = document.createRange();
    range.selectNodeContents(text);
    const bannerLines = new Set([...range.getClientRects()].map(rect => Math.round(rect.top))).size;
    return { ...measure(), bannerLines };
  } finally {
    text.replaceWith(original);
  }
}

function measure(selectors, mock) {
  const root = document.querySelector(mock ? "#web-main" : "#view");
  const result = { scroll: mock ? root.scrollTop : scrollY };
  for (const [name, pair] of Object.entries(selectors)) {
    const selector = pair[Number(mock)];
    const element = selector.startsWith("xpath=")
      ? document.evaluate(selector.slice("xpath=".length), document, null, XPathResult.FIRST_ORDERED_NODE_TYPE, null).singleNodeValue
      : document.querySelector(selector);
    if (!element) {
      result[name] = { missing: selector };
      continue;
    }
    const { x, y, width, height, right, bottom } = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    const range = document.createRange();
    range.selectNodeContents(element);
    result[name] = {
      textLines: range.getClientRects().length, lineHeight: parseFloat(style.lineHeight),
      display: style.display, align: style.textAlign,
      x, y, width, height, right, bottom,
      scrollWidth: element.scrollWidth, scrollHeight: element.scrollHeight,
      clientWidth: element.clientWidth, clientHeight: element.clientHeight,
      text: element.innerText, font: style.font, color: style.color, background: style.backgroundColor,
      border: style.borderBottom, leftRule: style.borderLeftWidth, gap: style.gap, padding: style.padding, weight: style.fontWeight, size: style.fontSize,
      selected: element.ariaSelected, pressed: element.ariaPressed, focused: element.matches(":focus"), hover: element.matches(":hover"),
      hit: element.contains(document.elementFromPoint(x + width / 2, y + height / 2)),
    };
    if (name === "empty") {
      const active = "#web-sidebar [data-open-proj].active";
      const link = mock && document.querySelector(active);
      if (mock && !link) result.empty = { missing: active };
      else result.empty.opened = mock ? link.dataset.openProj : new URLSearchParams(location.search).get("project");
    }
    if (name === "day") {
      const headings = [...root.querySelectorAll(selector)];
      const groups = headings.map(heading => mock ? heading.nextElementSibling : heading.closest(".timeline-day"));
      if (!groups.length || groups.includes(null)) {
        result.day = { missing: mock ? ".tl-day-head + .panel" : ".timeline-day" };
        continue;
      }
      result.day.groups = groups.map((group, index) => {
        const rows = group.querySelectorAll(mock ? ":scope.panel > .tl-item" : ":scope > article.timeline-event");
        return { text: headings[index].innerText, rows: rows.length };
      });
      result.day.older = [...root.querySelectorAll("button")].filter(button =>
        button.dataset.focus === "timeline-load-older" || button.innerText === "Load older")
        .map(button => button.innerText === "Load older" && button.matches(":enabled") && button.checkVisibility());
    }
  }
  return result;
}

export async function browseMetrics(evaluate, name, mock) {
  if (name.startsWith("toast-")) return evaluate("(" + measure + ")({toast:['#toasts .toast','#toasts .toast']}," + mock + ")");
  if (overlayState(name)) return evaluate("(" + measure + ")(" + JSON.stringify(overlaySelectors(name)) + "," + mock + ")");
  const page = name.startsWith("all-flows-")
    ? { filters: [".workspace-page>.seg", ".toolbar .seg-group"], activeFilter: [".workspace-page>.seg [aria-pressed=true]", "[data-flow-seg].active"] }
    : pages[name];
  if (!page) return null;
  const head = name === "sheet" || page === expandedTaskFilters ? {} : { heading: ["#view h1", "#web-main h1"], stage: ["#view .page-head", "#web-main .page-head"] };
  const expression = "(" + measure + ")(" + JSON.stringify({ ...head, ...page }) + "," + mock + ")";
  return evaluate(bannerPages.has(name)
    ? "(" + measureWithBanner + ")(() => " + expression + "," + JSON.stringify(BANNER_SENTENCE) + ")"
    : expression);
}

const without = (metrics, missing) => Object.fromEntries(Object.entries(metrics).filter(([key]) => !missing.includes(key)));

export function compareBrowse(name, portalMetrics, mockMetrics, width) {
  const missing = [...new Set([portalMetrics, mockMetrics].flatMap((metrics) =>
    Object.entries(metrics).filter(([, value]) => value?.missing !== undefined).map(([key]) => key)))];
  const absent = missing.map((element) => ({ element, missing: { portal: portalMetrics[element]?.missing ?? null, mock: mockMetrics[element]?.missing ?? null } }));
  const portal = without(portalMetrics, missing), mock = without(mockMetrics, missing);
  const dimensions = missing.length ? [] : compareMeasured(name, portal, mock, width);
  return [...absent, ...dimensions, ...compareText(name, portal, mock)];
}

const RECORDS = "task, decision, event and file records, ids, titles and timestamps differ between the fixture and the mock data";
const PROJECTS = "project names, directories and ids differ between the fixture and the mock data";
const PROJECT_PAGES = /^project-/;
// Elements whose words are not compared, each with the reason. An entry with states applies to the matching state names only.
const RECORD_TEXT = Object.freeze([
  { element: "head", states: /^(?!register$)/, reason: RECORDS },
  { element: "tab", states: /^flow-non-root$/, reason: "the flow state of the selected non-root task differs between the fixture and the mock data" },
  { element: "assignee", reason: "assignee names come from the task records" },
  ...["sheet", "body", "card", "row", "title", "facts", "file", "details", "summary", "step", "stamp", "option", "answer", "id",
    "toast", "rail", "recent", "directory", "budget", "error", "options"].map((element) => ({ element, reason: RECORDS })),
  ...["heading", "projectPath", "sidebar", "project", "daemon", "bar", "mark"].map((element) => ({ element, reason: PROJECTS })),
  { element: "stage", states: PROJECT_PAGES, reason: PROJECTS },
  { element: "stage", states: /^empty-project$/, reason: PROJECTS },
  { element: "columns", reason: "the portal grid cells carry no whitespace between them in innerText; the words are identical" },
]);
// Elements whose text holds counts taken from records; the words around the numbers are compared.
const NUMBERED_TEXT = Object.freeze(new Set(["revision", "tab", "tabs", "active", "filters", "activeFilter", "metric", "totals", "unavailable", "segments"]));

// Parts of a text that come from data, not from the interface words: the rest of the text is still compared.
const TEXT_FILTERS = Object.freeze([
  { element: "facets", pattern: /In \S+ (?=All projects)/, replacement: "In PROJECT ", reason: "the name of the scoped project is record data" },
  { element: "facets", pattern: /(Similar meaning is off\.).*$/, replacement: "$1", reason: "the fix sentence after the notice is daemon data" },
  { element: "list", pattern: / Remove a link…/, replacement: "", reason: "the item exists only for a task that has links; the fixture task and the mock task differ in links" },
  { element: "foot", pattern: / (?:Best match|Exact text|Pattern|Similar meaning)$/, replacement: " MODE", reason: "the label is asserted against the chosen mode in render-portal.mjs (modeLabel); the portal drives Pattern, the mock Best match" },
  { element: "form", pattern: /^Reopen \S+\?/, replacement: "Reopen ID?", reason: "the decision id is record data" },
  { element: "callout", pattern: /(Cannot read the project: ).*$/, replacement: "$1CAUSE", reason: "the cause of the read error, with its path, comes from the fixture; the cause runs to the end of the callout" },
  { element: "foot", pattern: /Move \d+ tasks/, replacement: "Move N tasks", reason: "the number of selected tasks is fixture data" },
  { element: "head", pattern: / ✕$/, replacement: "", reason: "the mock draws its close control as a glyph; the portal draws an icon" },
]);

function compareText(name, portal, mock) {
  const differences = [];
  const excluded = (element) => RECORD_TEXT.some((entry) => entry.element === element && (entry.states?.test(name) ?? true));
  const words = (element, page) => {
    let { text } = page[element];
    if (element === "empty" && page.projectPath) {
      const path = page.projectPath.text;
      const parts = text.split(path);
      if (!path || path !== page.empty.opened || parts.length !== 3 ||
          !parts[0].endsWith("ori project import SNAPSHOT in ") || !parts[1].startsWith(";") ||
          !parts[1].endsWith("Ori keeps this ledger in ") || !parts[2].startsWith("/.ori/.")) {
        differences.push({ element, path, opened: page.empty.opened, text });
      } else text = parts.join("PROJECT");
    }
    if (element === "day") {
      const { groups, older } = page.day;
      if (text !== groups[0].text) differences.push({ element, text, expected: groups[0].text });
      const rows = groups.reduce((sum, group) => sum + group.rows, 0);
      const expected = page === portal ? TIMELINE_PAGE_SIZE : MOCK_TIMELINE_ROWS[name];
      if (rows !== expected || (page === portal ? older.length !== 1 || !older[0] : older.length !== 0))
        differences.push({ element, rows, expected, older });
      text = groups.map((group, index) => {
        const partial = older.length > 0 && index === groups.length - 1;
        const count = group.rows + (partial ? "+" : "") + (group.rows === 1 && !partial ? " event" : " events");
        if (!group.rows || !group.text.endsWith("\n" + count)) {
          differences.push({ element, text: group.text, expected: count });
          return group.text;
        }
        return group.text.slice(0, -count.length);
      }).join(" | ");
    }
    const collapsed = TEXT_FILTERS.filter((filter) => filter.element === element)
      .reduce((value, { pattern, replacement }) => value.replace(pattern, replacement), text.replace(/\s+/g, " ").trim());
    return NUMBERED_TEXT.has(element) ? collapsed.replace(/\d+/g, "N") : collapsed;
  };
  for (const element of Object.keys(portal)) {
    if (typeof portal[element]?.text === "string" && typeof mock[element]?.text === "string" &&
        !excluded(element) && words(element, portal) !== words(element, mock))
      differences.push({ element, text: [portal, mock].map(page => element === "day"
        ? page.day.groups.map(group => group.text).join("\n") : page[element].text.slice(0, 320)) });
  }
  return differences;
}

function compareMeasured(name, portal, mock, width) {
  if (name.startsWith("toast-")) {
    const limit = Math.min(420, width - 36);
    if (portal.toast.width > limit || portal.toast.scrollWidth > portal.toast.clientWidth) {
      return [{ key:"toast.width", actual:portal.toast.width, expected:limit }];
    }
    return ["right","bottom","background","size","weight","padding","leftRule"].flatMap((key) => {
      const expected = mock.toast[key];
      const actual = portal.toast[key];
      const differs = typeof expected === "number" ? Math.abs(actual - expected) > 1 : actual !== expected;
      return differs ? [{ key, actual, expected }] : [];
    });
  }
  if (overlayState(name)) return compareOverlay(name, portal, mock);
  const differences = [];
  function compare(element, ...keys) {
    for (const key of keys) {
      let actual = portal[element][key];
      // Long paths wrap in place. Subtract only the additional measured lines below the first.
      if (key === "y" && portal.projectPath && !["heading", "stage"].includes(element)) {
        actual -= (portal.projectPath.textLines - 1) * portal.projectPath.lineHeight;
      }
      if (element === "row" && key === "height" && portal.directory) {
        actual -= (portal.directory.textLines - 1) * portal.directory.lineHeight;
      }
      const expected = mock[element][key];
      if (typeof actual === "number" ? Math.abs(actual - expected) > 1 : actual !== expected) {
        differences.push({ element, key, actual, expected });
      }
    }
  }
  if (portal.scroll || mock.scroll) differences.push({ key: "scroll", actual: portal.scroll, expected: mock.scroll });
  if (bannerPages.has(name) && (!(portal.bannerLines > 0) || portal.bannerLines !== mock.bannerLines))
    differences.push({ key: "bannerLines", actual: portal.bannerLines, expected: mock.bannerLines });
  if (portal.stage) {
    compare("stage", "x", "y", "right");
    compare("heading", "x", "y", "size", "weight", "color");
    if (portal.row) compare("row", "x", "right");
  }
  if (portal.placeholder) {
    compare("placeholder", "x", "y", "width", "height");
    compare("row", "y", "height");
  }
  if (portal.bar) {
    compare("bar", "width", "height");
    compare("metric", "x", "width", "height");
    if (!portal.metric.hit) differences.push({ key: "metric.hit", actual: false, expected: true });
    if (width >= 820) {
      compare("search", "width", "height");
      compare("project", "x", "y", "width", "height");
      compare("daemon", "y", "bottom");
    }
  }
  if (portal.sidebar && (width >= 820 || !portal.stage)) compare("sidebar", "x", "y", "width", "bottom");
  if (portal.tabs) {
    compare("tabs", "x", "y", "right", "height");
    compare("active", "selected", "height", "y", "border");
    compare("create", "y", "height");
    if (width >= 820) compare("create", "x", "right", "width");
    if (!portal.create.hit) differences.push({ key: "create.hit", actual: false, expected: true });
    if (!portal.active.border.startsWith("2px")) differences.push({ key: "active.border", actual: portal.active.border, expected: "2px" });
  }
  if (portal.rail) compare("rail", "x", "width");
  if (portal.columns && width >= 820 && portal.columns.display !== "grid") differences.push({ key: "columns.display", actual: portal.columns.display, expected: "grid" });
  if (portal.columns && width >= 820) {
    compare("columns", "height");
    compare("row", "height");
  }
  if (name === "calm") compare("row", "align", "height");
  if (portal.empty) compare("empty", "align");
  if (portal.error) compare("error", "x", "right");
  if (portal.logs) compare("logs", "pressed");
  if (portal.details && !portal.details.height) differences.push({ key: "details.height", actual: portal.details.height, expected: "more than 0" });
  if (name === "needs-selected") {
    compare("option", "pressed", "width", "height");
    compare("submit", "height");
    compare("row", "height");
  }
  if (name === "needs-kept") compare("answer", "x", "width");
  if (portal.taskFilters) compare("taskFilters", "height", "hit");
  if (portal.rootsToggle) {
    compare("rootsToggle", "height", "pressed");
    for (const [client, page] of Object.entries({ portal, mock })) {
      if (!page.rootsToggle.hit || !page.rootsToggle.height) differences.push({ client, element: "rootsToggle", expected: "visible and reachable" });
    }
  }
  if (portal.activeFilter && width >= 820) compare("filters", "height");
  if (portal.activeFilter) {
    compare("activeFilter", "pressed");
    if (portal.filters.scrollWidth > portal.filters.clientWidth) {
      differences.push({ key: "filters.scrollWidth", actual: portal.filters.scrollWidth, expected: portal.filters.clientWidth });
    }
    if (portal.activeFilter.height < portal.filters.height - 8) {
      differences.push({ key: "activeFilter.height", actual: portal.activeFilter.height, expected: portal.filters.height - 8 });
    }
  } else if (portal.filters) {
    compare("filters", "x", "width", "height");
    if (portal.head) compare("head", "x", "width", "height");
    // The All tasks tree has no timestamps and can omit a line for the time zone.
    if (name.startsWith("workspace-tasks")) {
      for (const element of ["filters", "head", "row"]) {
        const inset = (page) => page[element].y - page.stage.bottom;
        if (Math.abs(inset(portal) - inset(mock)) > 1) differences.push({ element, key: "inset", actual: inset(portal), expected: inset(mock) });
      }
    } else {
      compare("filters", "y");
      compare("row", "y");
    }
    if (width === 1440 && Math.abs(portal.row.height - 36) > 1) differences.push({ key: "row.height", actual: portal.row.height, expected: 36 });
    if (width >= 820) {
      compare("id", "height", "weight");
      const offset = (page) => page.id.x - page.row.x;
      if (Math.abs(offset(portal) - offset(mock)) > 1) differences.push({ key: "id.offset", actual: offset(portal), expected: offset(mock) });
      if (Math.abs(portal.id.y - portal.row.y - (mock.id.y - mock.row.y)) > 1) differences.push({ key: "id.top", actual: portal.id.y - portal.row.y, expected: mock.id.y - mock.row.y });
    }
  }
  if (portal.day) compare("day", "x", "y", "width", "height");
  if (portal.row && (name.startsWith("decisions-") || name === "project-decisions")) compare("row", "y");
  if (name === "decisions-matched") {
    compare("row", "height");
    compare("option", "width", "height", "y");
  }
  if (name === "workspace-flows" && width === 1440) compare("budget", "width");
  if (["project-files", "workspace-flows"].includes(name) && width === 1440) compare("row", "y", "height");
  if (name === "workspace-projects") {
    compare("segments", "x", "y", "width", "height");
    compare("note", "y", "height");
    compare("row", "y", "height");
  }
  if (portal.option && width === 1440) compare("option", "x", "width", "height");
  for (const element of ["assignee", "revision", "needsUnavailable", "sideUnavailable", "decisionUnavailable"]) {
    if (portal[element]) compare(element, "size", "weight", "color");
  }
  return differences;
}
