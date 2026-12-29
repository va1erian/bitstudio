"use strict";
// Markdown as the designer writes it, as elements. Text goes in as text and never as HTML, as
// a language model wrote it.

function make(tag, props = {}, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children.filter((child) => child !== null && child !== undefined));
  return node;
}

const INLINE = /(`[^`]+`)|(\*\*.+?\*\*)|(\*[^*\s][^*]*\*)|\[([^\]]+)\]\(([^)\s]+)\)/;

function inline(text, open) {
  const parts = [];
  while (text) {
    const found = INLINE.exec(text);
    if (!found) break;
    parts.push(text.slice(0, found.index));
    if (found[1]) parts.push(make("code", {}, found[1].slice(1, -1)));
    else if (found[2]) parts.push(make("strong", {}, ...inline(found[2].slice(2, -2), open)));
    else if (found[3]) parts.push(make("em", {}, ...inline(found[3].slice(1, -1), open)));
    else parts.push(link(found[4], found[5], open));
    text = text.slice(found.index + found[0].length);
  }
  parts.push(text);
  return parts;
}

// Only links to other pages of the design lead anywhere.
function link(words, target, open) {
  const page = target.split("#")[0];
  if (!open || !/^(README|[a-z_]+)\.md$/.test(page)) return make("span", {}, words);
  return make("button", { className: "link", onclick: () => open(page) }, words);
}

function cells(line) {
  return line.trim().replace(/^\||\|$/g, "").split("|").map((cell) => cell.trim());
}

function table(lines, open) {
  const row = (tag) => (line) => make("tr", {}, ...cells(line).map((cell) => make(tag, {}, ...inline(cell, open))));
  return make("div", { className: "wide" }, make("table", {},
    make("thead", {}, row("th")(lines[0])), make("tbody", {}, ...lines.slice(2).map(row("td")))));
}

function markdown(text, open) {
  const lines = text.split("\n");
  const page = document.createDocumentFragment();
  let at = 0;
  const take = (fits) => {
    const from = at;
    while (at < lines.length && fits(lines[at])) at += 1;
    return lines.slice(from, at);
  };
  while (at < lines.length) {
    const line = lines[at];
    const head = /^(#{1,4})\s+(.*)/.exec(line);
    const item = /^\s*([-*]|\d+\.)\s+/;
    if (!line.trim()) at += 1;
    else if (head) {
      page.append(make(`h${head[1].length}`, {}, ...inline(head[2], open)));
      at += 1;
    } else if (line.startsWith("```")) {
      at += 1;
      page.append(make("pre", {}, take((next) => !next.startsWith("```")).join("\n")));
      at += 1;
    } else if (line.trim().startsWith("|") && /^\s*\|?[\s:|-]+$/.test(lines[at + 1] ?? "")) {
      page.append(table(take((next) => next.trim().startsWith("|")), open));
    } else if (item.test(line)) {
      const list = make(/^\s*\d/.test(line) ? "ol" : "ul");
      let words = [];
      const end = () => words.length && list.append(make("li", {}, ...inline(words.join(" "), open)));
      for (const next of take((next) => next.trim() && !/^(#|```)/.test(next))) {
        if (item.test(next)) {
          end();
          words = [next.replace(item, "")];
        } else words.push(next.trim());
      }
      end();
      page.append(list);
    } else {
      const rest = take((next) => next.trim() && !/^(#{1,4}\s|```|\s*\||\s*([-*]|\d+\.)\s)/.test(next));
      if (!rest.length) at += 1;
      page.append(make("p", {}, ...inline((rest.length ? rest : [line]).join(" "), open)));
    }
  }
  return page;
}
