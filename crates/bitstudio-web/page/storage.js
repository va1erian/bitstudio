// Keeps the user's files in the browser's own database: `files` has the bytes of each
// path, or `null` for a folder, and `examples` how each example was installed. As the
// program tells of them, paths do not start with a `/`.
const STORED = ["projects", "settings"];

let database;
let warn = console.error;
const installs = new Map();
let watching = false;
// What changed in a project and could not be stored, by its name. It goes with the next
// change: with only a part of its files the project could not be opened again.
const owed = new Map();
// How many changes of the user are not stored yet.
let saving = 0;

// They would be lost with the page. It asks as for changes that were not saved.
addEventListener("beforeunload", (event) => {
  if (saving) event.preventDefault();
});

const done = (request) => new Promise((resolve, reject) => {
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

function refused(problem) {
  warn(`The browser does not store your files: ${problem?.message || problem?.name}\n` +
    "Download your project with Project > Download project.");
}

// Lets `fill` write files and notes on examples, all of it or nothing. Whether that
// worked comes later.
function write(fill) {
  return new Promise((resolve) => {
    let work;
    let why;
    const fail = () => {
      refused(why ?? work.error);
      resolve(false);
    };
    try {
      work = database.transaction(["files", "examples"], "readwrite");
    } catch (problem) {
      // The browser closes the database when its data is cleared.
      why = problem;
      fail();
      return;
    }
    work.oncomplete = () => resolve(true);
    work.onabort = fail;
    try {
      fill(work.objectStore("files"), work.objectStore("examples"));
      // Not only once the browser finds that no more comes: the page may be closed by then.
      work.commit();
    } catch (problem) {
      why = problem;
      work.abort();
    }
  });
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

// From now on, what changes in an example was changed by the user.
export function watch() {
  watching = true;
}

const lasting = (changes) => changes.filter(([path]) => STORED.includes(path.split("/")[0]));

function change(files, path, contents) {
  if (contents !== undefined) {
    files.put(contents, path);
    return;
  }
  files.delete(path);
  // And all that was in it: "0" comes right after "/".
  files.delete(IDBKeyRange.bound(`${path}/`, `${path}0`, false, true));
}

// The changes by the project that they are in, or by "" where that is none.
function sorted(changes) {
  const found = new Map();
  for (const one of changes) {
    const [top, name] = one[0].split("/");
    const key = top === "projects" && name ? name : "";
    if (!found.has(key)) found.set(key, []);
    found.get(key).push(one);
  }
  return found;
}

// Stores the changes of a project with what it still owes, and the note on an example.
async function store(name, changes) {
  // Only what each path is in the end, and in that order: a deletion that is tried again
  // must not hit what was made there since.
  const last = new Map(owed.get(name));
  for (const [path, contents] of changes) {
    last.delete(path);
    last.set(path, contents);
  }
  const all = [...last];
  // Until it is known to be stored: the next change may come before, and has it all then.
  owed.set(name, all);
  const latest = () => owed.get(name) === all;
  const stored = await write((files, examples) => {
    all.forEach((one) => change(files, ...one));
    if (installs.has(name)) examples.put(installs.get(name), name);
  });
  if (!latest()) return;
  if (stored) {
    owed.delete(name);
  } else if (!installs.has(name)) {
    // An example can come again, but of what the user made each file counts.
    const kept = await Promise.all(all.map((one) => write((files) => change(files, ...one))));
    if (latest()) owed.set(name, all.filter((_, at) => !kept[at]));
  }
}

// Those of each project at once, so that one that does not fit takes no other with it.
function storeAll(changes) {
  return Promise.all([...sorted(lasting(changes))].map((one) => store(...one)));
}

function noteChange(path) {
  const [top, name, folder] = path.split("/");
  // What was built is made again.
  if (top === "projects" && installs.has(name) && folder && folder !== "build") {
    installs.get(name).changed = true;
  }
}

// Stores `changes` in their order. Each is a path with what it is now: its bytes, `null`
// for a folder, `undefined` for nothing.
export async function keep(changes) {
  if (watching) changes.forEach(([path]) => noteChange(path));
  saving++;
  await storeAll(changes);
  saving--;
}

// Stores the `changes` that examples came with, which are pairs of a name and a hash.
// Waits until that is done: a slow computer takes seconds for it, and what the user saves
// meanwhile would wait behind it, to be lost when the page is closed.
export async function install(examples, changes) {
  examples.forEach(([name, hash]) => installs.set(name, { hash, changed: false }));
  await storeAll(changes);
}
