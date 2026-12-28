// A worker of BitStudio: loads the program that the page compiled and lets it do what
// the page wants of it.

// Before all else: a message that comes while something is awaited is lost if nothing
// listens yet.
const waiting = [];
const begun = new Promise((resolve) => {
  self.onmessage = ({ data }) => {
    self.onmessage = (event) => waiting.push(event);
    resolve(data);
  };
});

const { default: load, serve } = await import(
  new URL("bitstudio_web.js" + new URL(import.meta.url).search, import.meta.url));
const { module, role } = await begun;
await load({ module_or_path: module });
// This hears the page itself from here on.
serve(role, waiting);
