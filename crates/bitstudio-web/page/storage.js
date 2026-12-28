// Keeps the user's files in the browser's own database: `files` has the bytes of each
// path, or `null` for a folder, and `examples` how each example was installed. As the
// program tells of them, paths do not start with a `/`.
const STORED = ["projects", "settings"];

let database;
let warn = console.error;
const installs = new Map();
let watching = false;

const done = (request) => new Promise((resolve, reject) => {
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

function refused(problem) {
  warn(`The browser does not store your files: ${problem?.message}\n` +
    "Download your project with Project > Download project.");
}

function write(store, change) {
  try {
    const work = database.transaction(store, "readwrite");
    work.onabort = () => refused(work.error);
    change(work.objectStore(store));
    // Not only once the browser finds that no more comes: the page may be closed by then.
    work.commit();
  } catch (problem) {
    // The browser closes the database when its data is cleared.
    refused(problem);
  }
}

// Two tabs would write over each other's files. Whether this is the only one.
export function alone() {
  if (!navigator.locks) return true;
  return new Promise((resolve) => {
    navigator.locks.request("bitstudio", { ifAvailable: true }, (lock) => {
      resolve(Boolean(lock));
      // Held for as long as the page is there.
      return lock && new Promise(() => {});
    });
  });
}

// Waits until the other tab is closed.
export function turn() {
  return new Promise((resolve) => {
    navigator.locks.request("bitstudio", () => {
      resolve();
      return new Promise(() => {});
    });
  });
}

// Opens the database and returns all files as pairs of a path and its bytes. `show` is
// told of what goes wrong later.
export async function open(show) {
  warn = show;
  const request = indexedDB.open("bitstudio", 1);
  request.onupgradeneeded = () => {
    request.result.createObjectStore("files");
    request.result.createObjectStore("examples");
  };
  database = await done(request);
  // Without this a browser that runs out of space may drop everything.
  navigator.storage?.persist?.().catch(() => {});
  const all = async (name) => {
    const store = database.transaction(name).objectStore(name);
    const [keys, values] = await Promise.all([done(store.getAllKeys()), done(store.getAll())]);
    return keys.map((key, at) => [key, values[at]]);
  };
  for (const [name, install] of await all("examples")) installs.set(name, install);
  return all("files");
}

// Whether the example is not there in this version and may be put there. `taken` says
// whether there is a project of that name: unless it was installed, it is the user's own.
export function outdated(name, hash, taken) {
  const install = installs.get(name);
  return install ? !install.changed && install.hash !== hash : !taken;
}

function note(name, install) {
  installs.set(name, install);
  write("examples", (store) => store.put(install, name));
}

// Notes how an example was installed, once its files are stored.
export function installed(name, hash) {
  note(name, { hash, changed: false });
}

// From now on, what changes in an example was changed by the user.
export function watch() {
  watching = true;
}

function noteChange(path) {
  const [, name, folder] = path.split("/");
  const install = installs.get(name);
  // What was built is made again.
  if (watching && install && !install.changed && folder && folder !== "build") {
    note(name, { ...install, changed: true });
  }
}

// Stores what `path` is now: its bytes, `null` for a folder, `undefined` for nothing.
export function keep(path, contents) {
  const [top] = path.split("/");
  if (!STORED.includes(top)) return;
  if (top === "projects") noteChange(path);
  write("files", (store) => {
    if (contents !== undefined) {
      store.put(contents, path);
      return;
    }
    store.delete(path);
    // And all that was in it: "0" comes right after "/".
    store.delete(IDBKeyRange.bound(`${path}/`, `${path}0`, false, true));
  });
}
