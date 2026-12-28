# SPDX-License-Identifier: Apache-2.0
"""Source rewriting from Python: edits come back as text, and a refused edit
raises ValueError and records nothing."""

import tempfile
import unittest
from pathlib import Path

import verilox

CHILD = """\
module child (
  input  logic a, // data
  output logic y
);
  assign y = a;
endmodule
"""

TOP = """\
module top (input logic p, output logic q);
  child u (.a(p), .y(q));
endmodule
"""


class Rewrite(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        root = Path(self.dir.name)
        (root / "child.sv").write_text(CHILD, newline="\n")
        (root / "top.sv").write_text(TOP, newline="\n")
        self.design = verilox.compile([str(root / "child.sv"), str(root / "top.sv")])

    def tearDown(self):
        self.dir.cleanup()

    def test_rename_port_edits_both_files(self):
        r = verilox.Rewriter(self.design)
        r.rename("child", "a", "din")
        files = {Path(p).name: text for p, text in r.finish()}
        self.assertEqual(
            files["child.sv"], CHILD.replace("logic a,", "logic din,").replace("y = a", "y = din")
        )
        self.assertEqual(files["top.sv"], TOP.replace(".a(p)", ".din(p)"))
        self.assertEqual(r.finish(), [])

    def test_edited_files_have_the_names_of_locations(self):
        r = verilox.Rewriter(self.design)
        r.insert("child", "logic t;")
        [(path, _)] = r.finish()
        self.assertEqual(path, self.design.instance("top.u").ports[0].location.file)

    def test_add_remove_and_insert(self):
        r = verilox.Rewriter(self.design)
        r.add_port("child", "input", "logic [3:0]", "b")
        r.remove_port("child", "y")
        r.insert("child", "logic t;")
        files = dict(r.finish())
        (child,) = [t for p, t in files.items() if p.endswith("child.sv")]
        self.assertEqual(
            child,
            "module child (\n  input  logic a, // data\n  input logic [3:0] b\n);\n"
            "  assign y = a;\n  logic t;\nendmodule\n",
        )

    def test_edits_compile_in_place_of_their_files(self):
        r = verilox.Rewriter(self.design)
        r.rename("child", "a", "din")
        folder = Path(self.dir.name)
        files = [folder / "child.sv", folder / "top.sv"]
        design = verilox.compile(files, texts=dict(r.finish()))
        self.assertEqual(design.diagnostics, [])
        self.assertEqual(design.signal("top.u.din").width, 1)
        self.assertEqual(design.emit().count("module child"), 1)

    def test_edited_texts_keep_their_names(self):
        folder = Path(self.dir.name)
        name = f"{folder}/../{folder.name}/child.sv"
        texts = {name: CHILD}
        for old, new in [("a", "din"), ("din", "word")]:
            design = verilox.compile([folder / "child.sv"], texts=texts)
            self.assertEqual(design.instance("child").location.file, name)
            r = verilox.Rewriter(design)
            r.rename("child", old, new)
            texts.update(r.finish())
        self.assertEqual(list(texts), [name])
        self.assertIn("y = word", texts[name])

    def test_crlf_file_keeps_its_line_endings(self):
        path = Path(self.dir.name) / "child.sv"
        path.write_text(CHILD, newline="\r\n")
        r = verilox.Rewriter(verilox.compile([str(path)]))
        r.insert("child", "logic t;")
        for p, text in r.finish():
            Path(p).write_text(text, newline="")
        expected = CHILD.replace("endmodule", "  logic t;\nendmodule")
        self.assertEqual(path.read_bytes(), expected.replace("\n", "\r\n").encode())

    def test_replace_nodes(self):
        text = "`define ONE 1\nmodule m (input [3:0] a, output [3:0] y, z);\n" \
            "  assign y = a * 2;  // twice\n  assign z = a + `ONE;\nendmodule\n"
        design = verilox.compile(texts={"m.sv": text})
        [root] = design.syntax()
        rewriter = verilox.Rewriter(design)
        product = next(n for n in root.walk("BinaryExpr") if n.text == "a * 2")
        rewriter.replace(product.child("NameExpr"), "a + y")
        with self.assertRaisesRegex(ValueError, "same text"):
            rewriter.replace(product, "a")
        with self.assertRaisesRegex(ValueError, "macro 'ONE'"):
            rewriter.replace(next(n for n in root.walk("LiteralExpr") if n.text == "1"), "2")
        with self.assertRaisesRegex(ValueError, "does not parse"):
            rewriter.replace(root.child("ModuleDecl").child("PortList").parent.children[-1], "assign")
        other = verilox.compile(texts={"m.sv": text})
        with self.assertRaisesRegex(ValueError, "another design"):
            rewriter.replace(other.syntax()[0].children[0], "")
        self.assertEqual(rewriter.finish(), [("m.sv", text.replace("a * 2", "(a + y) * 2"))])

    def test_replace_declaration_in_block(self):
        text = "module m (input a, output logic y);\n  always_comb begin\n" \
            "    logic t;\n    logic u;\n    t = a;\n    y = t;\n  end\nendmodule\n"
        design = verilox.compile(texts={"m.sv": text})
        rewriter = verilox.Rewriter(design)
        first, second = design.syntax()[0].walk("DataDecl")
        rewriter.replace(first, "logic [1:0] t;")
        rewriter.replace(second, "")
        expected = text.replace("logic t;", "logic [1:0] t;").replace("    logic u;\n", "")
        self.assertEqual(rewriter.finish(), [("m.sv", expected)])

    def test_replacements_that_break_the_file_stay(self):
        design = verilox.compile(texts={"m.sv": "`define P (\nmodule m;\n  wire a = 1;\nendmodule\n"})
        rewriter = verilox.Rewriter(design)
        rewriter.replace(next(design.syntax()[0].walk("LiteralExpr")), "`P 1")
        for _ in range(2):
            with self.assertRaisesRegex(ValueError, "m.sv would not parse in line 3"):
                rewriter.finish()

    def test_refused_edits_raise_value_error(self):
        r = verilox.Rewriter(self.design)
        with self.assertRaisesRegex(ValueError, "module 'nope' is not defined"):
            r.rename("nope", "a", "b")
        with self.assertRaisesRegex(ValueError, "not a valid identifier"):
            r.rename("child", "a", "2x")
        with self.assertRaisesRegex(ValueError, "unknown port direction"):
            r.add_port("child", "sideways", "", "b")
        self.assertEqual(r.finish(), [])

    def test_edits_of_the_same_text_are_refused(self):
        r = verilox.Rewriter(self.design)
        r.rename("child", "a", "din")
        with self.assertRaisesRegex(ValueError, "two edits change the same text"):
            r.remove_port("child", "a")
        self.assertEqual(len(r.finish()), 2)

    def test_edits_that_finish_refuses_stay(self):
        path = Path(self.dir.name) / "latin.sv"
        path.write_bytes(b"module m (input logic a);\n  // \xb5m\nendmodule\n")
        r = verilox.Rewriter(verilox.compile([str(path)]))
        r.rename("m", "a", "b")
        for _ in range(2):
            with self.assertRaisesRegex(ValueError, "latin.sv is not UTF-8"):
                r.finish()


if __name__ == "__main__":
    unittest.main()
