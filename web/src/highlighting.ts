type NoteKind = "md" | "txt" | "csv";

const CSV_COLORS = [
  "syntax-csv-0",
  "syntax-csv-1",
  "syntax-csv-2",
  "syntax-csv-3",
  "syntax-csv-4",
];

function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (character) => {
    switch (character) {
      case "&": return "&amp;";
      case "<": return "&lt;";
      case ">": return "&gt;";
      case '"': return "&quot;";
      default: return "&#39;";
    }
  });
}

function highlightInline(text: string): string {
  const tokens = text.split(/(`[^`]*`|\[[^\]]+\]\([^)]+\)|\*\*[^*]+\*\*|~~[^~]+~~|\*[^*]+\*)/g);
  return tokens.map((token) => {
    if (token.startsWith("`") && token.endsWith("`")) {
      return `<span class="syntax-code">${escapeHtml(token)}</span>`;
    }
    if (token.startsWith("[") && token.includes("](")) {
      return `<span class="syntax-link">${escapeHtml(token)}</span>`;
    }
    if (token.startsWith("**") || token.startsWith("*") || token.startsWith("~~")) {
      return `<span class="syntax-emphasis">${escapeHtml(token)}</span>`;
    }
    return escapeHtml(token);
  }).join("");
}

function highlightMarkdown(source: string): string {
  let inFence = false;
  return source.split(/(\r\n|\n|\r)/).map((part) => {
    if (/^(?:\r\n|\n|\r)$/.test(part)) return escapeHtml(part);
    const fence = part.match(/^(\s{0,3})(```|~~~)/);
    if (fence) {
      inFence = !inFence;
      return `<span class="syntax-code">${escapeHtml(part)}</span>`;
    }
    if (inFence) return `<span class="syntax-code">${escapeHtml(part)}</span>`;

    const heading = part.match(/^(\s{0,3}#{1,6})(\s+)(.*)$/);
    if (heading) {
      return `<span class="syntax-heading-marker">${escapeHtml(heading[1])}</span>${escapeHtml(heading[2])}<span class="syntax-heading">${highlightInline(heading[3])}</span>`;
    }
    const prefix = part.match(/^(\s*(?:[-*+]\s+|\d+\.\s+|>\s+|-\s+\[[ xX]\]\s*))/);
    if (prefix) {
      return `${escapeHtml(prefix[1])}<span class="syntax-list">${highlightInline(part.slice(prefix[1].length))}</span>`;
    }
    return highlightInline(part);
  }).join("") || "&nbsp;";
}

function highlightCsv(source: string): string {
  if (!source) return "&nbsp;";
  let column = 0;
  let quoted = false;
  let start = 0;
  let index = 0;
  let html = "";
  while (index < source.length) {
    const character = source[index];
    if (character === '"') {
      if (quoted && source[index + 1] === '"') {
        index += 2;
        continue;
      }
      quoted = !quoted;
    }
    if (!quoted && (character === "," || character === "\r" || character === "\n")) {
      let end = index + 1;
      if (character === "\r" && source[index + 1] === "\n") end += 1;
      html += `<span class="${CSV_COLORS[column % CSV_COLORS.length]}">${escapeHtml(source.slice(start, end))}</span>`;
      start = end;
      if (character === ",") column += 1;
      else column = 0;
      index = end;
      continue;
    }
    index += 1;
  }
  if (start < source.length) {
    html += `<span class="${CSV_COLORS[column % CSV_COLORS.length]}">${escapeHtml(source.slice(start))}</span>`;
  }
  return html;
}

export function highlightSource(source: string, kind: NoteKind): string {
  return kind === "csv" ? highlightCsv(source) : highlightMarkdown(source);
}
