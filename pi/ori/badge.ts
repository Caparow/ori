import type { Theme } from "@earendil-works/pi-coding-agent";
import {
  colorToOklch, colorToRgb, foregroundAnsi, indexedColor, mixColors, parseColor, visibleWidth, type Color,
} from "@earendil-works/pi-tui";
import { UNREADABLE_TAB, type workspaceAttention } from "./ui/attention.js";

const WIDE_BORDER = 120;
const SURFACE = { light: parseColor("#f7f6f6"), dark: parseColor("#21252c") };
// Pony border tints, from red through violet. A soft RGB blend alone often rounds to grey in 256 colours.
const SWATCHES = {
  light: [217, 222, 151, 152, 153, 189, 225],
  dark: [95, 94, 22, 23, 24, 60, 96],
};

function fill(theme: Theme, tint: Color, weight: number) {
  if (theme.getColorMode() === "256color") {
    const { h, c } = colorToOklch(tint);
    if (c >= 0.01) {
      const distance = (color: Color) => {
        const gap = Math.abs(h - colorToOklch(color).h);
        return Math.min(gap, 360 - gap);
      };
      return SWATCHES[theme.appearance].map(indexedColor).reduce((a, b) => distance(a) <= distance(b) ? a : b);
    }
  }
  return mixColors(SURFACE[theme.appearance], tint, weight, "srgb");
}

function luminance(color: Color) {
  const { r, g, b } = colorToRgb(color);
  function linear(channel: number) {
    const s = Math.round(channel) / 255;
    return s > 0.04045 ? ((s + 0.055) / 1.055) ** 2.4 : s / 12.92;
  }
  return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
}

function palette(theme: Theme, pending: boolean) {
  const source = pending ? "warning" : "border";
  // Pi may supply guessed RGB for default or dimmed terminal colours. Check the original tokens.
  for (const role of [source, "muted"] as const) {
    if (!theme.colors?.[role] || /\x1b\[(?:39|38;5;(?:\d|1[0-5]))m/.test(theme.getFgAnsi(role))) return;
  }
  const mode = theme.getColorMode();
  function emitted(color: Color) {
    if (mode === "truecolor" || color.kind === "indexed") return color;
    // Use Pi's own quantisation (SGR 38;5;n) before measuring contrast.
    return indexedColor(Number(foregroundAnsi(color, mode).split(";")[2].slice(0, -1)));
  }
  const bg = emitted(fill(theme, theme.colors[source], pending ? 0.24 : 0.20));
  const base = luminance(bg) + 0.05;
  const target = parseColor(1.05 / base >= base / 0.05 ? "#fff" : "#000");
  function readable(ink: Color) {
    // Smallest whole-percent adjustment clearing Pony's 4.55:1 text contrast on this fill.
    for (let percent = 0; percent < 100; percent++) {
      const color = emitted(mixColors(ink, target, percent / 100, "srgb"));
      const light = luminance(color) + 0.05;
      if (Math.max(light, base) / Math.min(light, base) >= 4.55) return color;
    }
    return target;
  }
  return { bg, muted: readable(theme.colors.muted), warning: pending ? readable(theme.colors.warning) : undefined };
}

function label(...parts: string[]) {
  return ["🧙", ...parts.filter(Boolean)].join(" ");
}

export function projectBadge(read?: Awaited<ReturnType<typeof workspaceAttention>>) {
  const counts = read?.project ? read.status.counts : undefined;
  const tasks = counts?.openTasks ? String(counts.openTasks) : "";
  const decisions = counts?.openDecisions ? "💬 " + counts.openDecisions : "";
  const mark = read?.unavailable ? UNREADABLE_TAB : "";
  const plain = label(tasks, decisions, mark);

  function render(theme: Theme, width: number, shortcut?: string) {
    const padded = shortcut && visibleWidth(plain) + 2 <= width;
    const hint = padded && width >= WIDE_BORDER ? " · " + shortcut : "";
    const colors = hint ? palette(theme, !!decisions) : undefined;
    function paint(text: string, role: "muted" | "warning" = "muted") {
      if (!text) return "";
      return colors ? theme.style(text, { fg: colors[role] }) : theme.fg(role, text);
    }
    const questions = paint(decisions, "warning");
    const diagnostic = paint(mark);
    const full = label(paint(tasks), questions, diagnostic);
    if (!padded) {
      const choices = [full, label(questions, diagnostic), label(diagnostic), label()];
      return choices.find(text => visibleWidth(text) <= width) ?? "";
    }
    const line = " " + full + paint(hint) + " ";
    if (colors) return theme.style(line, { bg: colors.bg });
    // Pi trims trailing whitespace when measuring the clickable span of a wide badge.
    return hint ? line + "\x1b[49m" : line;
  }
  return { plain, render };
}
