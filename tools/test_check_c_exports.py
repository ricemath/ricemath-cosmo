#!/usr/bin/env python3
"""Tests of the header reader in tools/check_c_exports.py (standard library, unittest)."""

import importlib
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

check_c_exports = importlib.import_module("check_c_exports")


class DeclaredNamesTest(unittest.TestCase):
    def names(self, text):
        return check_c_exports.declared_names(text)

    def test_name_in_comment_is_not_declared(self):
        text = "/* rm_old_name(int) is gone */\n// rm_other(void);\nint rm_new(void);\n"
        self.assertEqual(self.names(text), {"rm_new"})

    def test_callback_parameter_is_not_declared(self):
        text = "int rm_apply(int (*rm_cb)(double), double x);\n"
        self.assertEqual(self.names(text), {"rm_apply"})

    def test_declaration_on_three_lines(self):
        text = "int rm_three(\n    int a,\n    double b);\n"
        self.assertEqual(self.names(text), {"rm_three"})

    def test_macro_is_not_declared(self):
        text = "#define rm_macro(a) ((a) + 1)\n#define RM_COSMO_OK 0\nint rm_real(void);\n"
        self.assertEqual(self.names(text), {"rm_real"})

    def test_static_inline_function_is_not_declared(self):
        text = "static inline int rm_inline(int a) { return a; }\nint rm_kept(void);\n"
        self.assertEqual(self.names(text), {"rm_kept"})

    def test_typedef_and_struct_field_are_not_declared(self):
        text = (
            "typedef int (*rm_callback_t)(int);\n"
            "typedef struct rm_s {\n    void (*rm_field)(int);\n} rm_s;\n"
            "int rm_fn(void);\n"
        )
        self.assertEqual(self.names(text), {"rm_fn"})

    def test_extern_c_block_declarations_are_kept(self):
        text = (
            '#ifdef __cplusplus\nextern "C" {\n#endif\n'
            "int rm_inside(void);\n"
            "#ifdef __cplusplus\n}\n#endif\n"
        )
        self.assertEqual(self.names(text), {"rm_inside"})

    def test_backslash_continued_macro_is_not_declared(self):
        text = "#define rm_long(a) \\\n    ((a) + 1)\nint rm_after(void);\n"
        self.assertEqual(self.names(text), {"rm_after"})

    def test_non_rm_names_are_ignored(self):
        text = "int other_fn(void);\nint xrm_fn(void);\nint RM_UPPER(void);\n"
        self.assertEqual(self.names(text), set())


if __name__ == "__main__":
    unittest.main()
