// Values the stylesheet does not publish as custom properties, and the in-page colour probe. Colours, spacing and
// sizes that tokens.css defines are read from the page at run time and never copied here.
export const PHONE_VIEWPORT_WIDTH = 760;
export const TREE_NARROW_WIDTH = PHONE_VIEWPORT_WIDTH;
export const TOUCH_VIEWPORT_WIDTH = 520;
/** In-page expression for a root length custom property in pixels, e.g. rootTokenPx("--rail"); lengths such as min() resolve. */
export const rootTokenPx = (name) => `(() => {
  const probe = document.createElement("span");
  probe.style.cssText = "position:absolute;visibility:hidden;width:var(${name})";
  document.body.append(probe);
  const px = parseFloat(getComputedStyle(probe).width);
  probe.remove();
  return px;
})()`;
/** Viewport widths of the layout matrix: not stylesheet breakpoints. */
export const DESKTOP_VIEWPORT_WIDTH = 1440;
export const DESKTOP_VIEWPORT_HEIGHT = 900;
export const TABLET_VIEWPORT_WIDTH = 820;
export const PHONE_DEVICE_WIDTH = 390;
export const RAIL_STACK_WIDTH = 960;
export const RAIL_NARROW_WIDTH = 1160;
export const RAIL_NARROW_COLUMN = 268;
export const RAIL_NARROW_GAP = 16;
export const RAIL_GAP = 22;
export const STAGE_WIDE_VIEWPORT = 1600;
export const STAGE_MAX_WIDTH = 1260;
export const TREE_PHONE_WIDTH = 480;
export const NARROW_INDENT_LEVELS = 6;
export const DRAWER_MAX_WIDTH = 760;
export const DRAWER_WIDTH_FRACTION = 0.96;
export const GUIDE_CADENCE = Object.freeze(["3px", "6px"]);
export const DISCLOSURE_GLYPH_SIZE = "16px";
export const GROUP_HEAD_LINE = 18;
export const HAIRLINE = 1;
export const ROW_COLUMN_GAP = 8;
export const GUIDE_TOP_OFFSET = 7;
export const PHONE_ROW_STACK = 8;
export const PHONE_ROW_SINGLE_LINE = 70;
export const PHONE_CELL_TALL = 41;
export const PHONE_SIDE_TALL = 24;
export const FLOW_PULSE_MS = Object.freeze({ inactive: 0, running: 1600, waiting: 1600, paused: 1600, closed: 0 });
export const FLOW_STATES = Object.freeze(Object.keys(FLOW_PULSE_MS));

export const FLOW_MOTION_SOURCE = `function flowMotion(dot) {
  const style=getComputedStyle(dot), animation=dot.getAnimations()[0], snapshots=[];
  if(!animation) return {duration:0,snapshots};
  const duration=animation.effect.getTiming().duration;
  animation.pause();
  for(const fraction of [.1,.4,.7]) {
    animation.currentTime=duration*fraction;
    snapshots.push(dot.dataset.state==="running"?style.boxShadow:style.opacity);
  }
  animation.play();
  return {duration,snapshots};
}`;
const WCAG_SRGB_LINEAR_THRESHOLD = 0.04045;

/** WCAG relative luminance of a colour whose first three entries are the 0-255 red, green and blue channels. */
function relativeLuminance(rgb) {
  return rgb.slice(0, 3).map((channel) => channel / 255)
    .map((v) => v <= WCAG_SRGB_LINEAR_THRESHOLD ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
}

/** WCAG contrast ratio between two `[r, g, b]` colours. */
export function contrastRatio(a, b) {
  const [x, y] = [relativeLuminance(a), relativeLuminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/** Source defining `relativeLuminance` and `contrastRatio` in the page. */
export const CONTRAST_SOURCE = `const WCAG_SRGB_LINEAR_THRESHOLD=${WCAG_SRGB_LINEAR_THRESHOLD};${relativeLuminance};${contrastRatio};`;

/** Source of `resolveStyle(property, css)`: the computed value a CSS expression such as `var(--ink)` gives the property. */
export const RESOLVE_STYLE_SOURCE = `const resolveStyle = (property, css) => {
  const probe = document.createElement("span");
  probe.style[property] = css;
  document.body.append(probe);
  const value = getComputedStyle(probe)[property];
  probe.remove();
  return value;
};`;

/** Source of `resolveColour(css)`: the computed colour of a CSS colour expression such as `var(--ink)`. */
export const RESOLVE_COLOUR_SOURCE = RESOLVE_STYLE_SOURCE + `
const resolveColour = (css) => resolveStyle("color", css);`;

/** Source of `tokenPx(element, name)`: a length custom property as seen from the element, in pixels. */
export const TOKEN_PX_SOURCE = `const tokenPx = (element, name) => {
  const probe = document.createElement("span");
  probe.style.cssText = "position:absolute;visibility:hidden;width:var(" + name + ")";
  element.append(probe);
  const px = parseFloat(getComputedStyle(probe).width);
  probe.remove();
  return px;
};`;
