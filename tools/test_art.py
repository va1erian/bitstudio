"""Tests that the art tools call nothing that one of their modules no longer has, and that no
table of theirs gives a name twice.

Only Blender runs the models, so this reads the sources and runs none of them.

    python tools/test_art.py
"""

import ast
import pathlib
import unittest

TOOLS = pathlib.Path(__file__).resolve().parent


def defined(tree):
    """The names that a module gives at its top level."""
    names = set()
    waiting = list(tree.body)
    while waiting:
        node = waiting.pop()
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            names.add(node.name)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            names.update(alias.asname or alias.name.split(".")[0] for alias in node.names)
        elif isinstance(node, ast.Name) and isinstance(node.ctx, ast.Store):
            names.add(node.id)
        else:
            waiting.extend(ast.iter_child_nodes(node))
    return names


def doubled(source):
    """The names that a table of a module has twice. Python keeps the last one and says nothing,
    so that two people who add the same name to a table change each other's pictures."""
    found = []
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, ast.Dict):
            keys = [key.value for key in node.keys if isinstance(key, ast.Constant)]
            found += sorted({key for key in keys if keys.count(key) > 1}, key=str)
    return found


def missing(sources):
    """What the modules of `sources`, {name: text}, ask of each other and is not there."""
    trees = {name: ast.parse(text) for name, text in sources.items()}
    given = {name: defined(tree) for name, tree in trees.items()}
    found = []
    for name, tree in trees.items():
        nodes = list(ast.walk(tree))
        modules = {alias.asname or alias.name: alias.name
                   for node in nodes if isinstance(node, ast.Import) for alias in node.names if alias.name in trees}
        # A variable or an argument may be called like a module, and is then not that module.
        own = {node.id for node in nodes if isinstance(node, ast.Name) and isinstance(node.ctx, ast.Store)}
        own |= {node.arg for node in nodes if isinstance(node, ast.arg)}
        for node in nodes:
            if isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name) and node.value.id in modules.keys() - own:
                asked = [(modules[node.value.id], node.attr)]
            elif isinstance(node, ast.ImportFrom) and node.module in trees:
                asked = [(node.module, alias.name) for alias in node.names]
            else:
                continue
            found += [f"{name}.py:{node.lineno}: {module}.{what}" for module, what in asked if what not in given[module]]
    return sorted(found)


class ArtTools(unittest.TestCase):
    def test_a_call_of_something_that_is_gone_is_found(self):
        sources = {"land": "def cottage():\n    pass\n",
                   "frost": "import land\nfrom land import cottage, mount\n\n\ndef town():\n    land.hamlet()\n"}
        self.assertEqual(missing(sources), ["frost.py:2: land.mount", "frost.py:6: land.hamlet"])

    def test_every_name_that_is_asked_for_is_there(self):
        for art in ("emberfall_art", "landing_art"):
            paths = [*(TOOLS / "clay").glob("*.py"), *(TOOLS / art).glob("*.py")]
            self.assertEqual(missing({path.stem: path.read_text("utf-8") for path in paths}), [])

    def test_a_name_that_a_table_has_twice_is_found(self):
        self.assertEqual(doubled('COLORS = {"q0": 1, "q1": 2, "q0": 3}\n'), ["q0"])

    def test_no_table_has_a_name_twice(self):
        folders = (TOOLS / "clay", TOOLS / "emberfall_art", TOOLS / "landing_art")
        for path in [path for folder in folders for path in folder.glob("*.py")]:
            self.assertEqual(doubled(path.read_text("utf-8")), [], path.name)


if __name__ == "__main__":
    unittest.main()
