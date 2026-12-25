"""Tests of the header reader in tools/check_c_exports.py (standard library, unittest)."""

import importlib
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

check_c_exports = importlib.import_module("check_c_exports")


class DeclaredNamesTest(unittest.TestCase):
    """Header reader: which rm_ names are file-level function declarations."""

    def names(self, text: str) -> set[str]:
        """Return the declared names of a header text."""
        return check_c_exports.declared_names(text)

    def test_name_in_comment_is_not_declared(self) -> None:
        """A name inside a comment is not a declaration."""
        text = "/* rm_old_name(int) is gone */\n// rm_other(void);\nint rm_new(void);\n"
        self.assertEqual(self.names(text), {"rm_new"})

    def test_callback_parameter_is_not_declared(self) -> None:
        """A callback parameter named rm_ is not a declaration."""
        text = "int rm_apply(int (*rm_cb)(double), double x);\n"
        self.assertEqual(self.names(text), {"rm_apply"})

    def test_declaration_on_three_lines(self) -> None:
        """A declaration that spans three lines is read once."""
        text = "int rm_three(\n    int a,\n    double b);\n"
        self.assertEqual(self.names(text), {"rm_three"})

    def test_macro_is_not_declared(self) -> None:
        """A function-like macro is not a declaration."""
        text = "#define rm_macro(a) ((a) + 1)\n#define RM_COSMO_OK 0\nint rm_real(void);\n"
        self.assertEqual(self.names(text), {"rm_real"})

    def test_static_inline_function_is_not_declared(self) -> None:
        """A static inline function is not exported, so it is not a declaration."""
        text = "static inline int rm_inline(int a) { return a; }\nint rm_kept(void);\n"
        self.assertEqual(self.names(text), {"rm_kept"})

    def test_typedef_and_struct_field_are_not_declared(self) -> None:
        """A typedef and a function pointer field are not declarations."""
        text = (
            "typedef int (*rm_callback_t)(int);\n"
            "typedef struct rm_s {\n    void (*rm_field)(int);\n} rm_s;\n"
            "int rm_fn(void);\n"
        )
        self.assertEqual(self.names(text), {"rm_fn"})

    def test_extern_c_block_declarations_are_kept(self) -> None:
        """Declarations inside an extern "C" block are kept."""
        text = (
            '#ifdef __cplusplus\nextern "C" {\n#endif\n'
            "int rm_inside(void);\n"
            "#ifdef __cplusplus\n}\n#endif\n"
        )
        self.assertEqual(self.names(text), {"rm_inside"})

    def test_backslash_continued_macro_is_not_declared(self) -> None:
        """A macro continued over lines with a backslash is not a declaration."""
        text = "#define rm_long(a) \\\n    ((a) + 1)\nint rm_after(void);\n"
        self.assertEqual(self.names(text), {"rm_after"})

    def test_non_rm_names_are_ignored(self) -> None:
        """Names that do not start with rm_ are ignored, in any case."""
        text = "int other_fn(void);\nint xrm_fn(void);\nint RM_UPPER(void);\n"
        self.assertEqual(self.names(text), set())


if __name__ == "__main__":
    unittest.main()
