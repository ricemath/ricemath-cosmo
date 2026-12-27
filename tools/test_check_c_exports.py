"""Tests of the header reader in tools/check_c_exports.py (standard library, unittest)."""

import importlib
import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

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
        assert self.names(text) == {"rm_new"}

    def test_callback_parameter_is_not_declared(self) -> None:
        """A callback parameter named rm_ is not a declaration."""
        text = "int rm_apply(int (*rm_cb)(double), double x);\n"
        assert self.names(text) == {"rm_apply"}

    def test_declaration_on_three_lines(self) -> None:
        """A declaration that spans three lines is read once."""
        text = "int rm_three(\n    int a,\n    double b);\n"
        assert self.names(text) == {"rm_three"}

    def test_macro_is_not_declared(self) -> None:
        """A function-like macro is not a declaration."""
        text = "#define rm_macro(a) ((a) + 1)\n#define RM_COSMO_OK 0\nint rm_real(void);\n"
        assert self.names(text) == {"rm_real"}

    def test_static_inline_function_is_not_declared(self) -> None:
        """A static inline function is not exported, so it is not a declaration."""
        text = "static inline int rm_inline(int a) { return a; }\nint rm_kept(void);\n"
        assert self.names(text) == {"rm_kept"}

    def test_typedef_and_struct_field_are_not_declared(self) -> None:
        """A typedef and a function pointer field are not declarations."""
        text = (
            "typedef int (*rm_callback_t)(int);\n"
            "typedef struct rm_s {\n    void (*rm_field)(int);\n} rm_s;\n"
            "int rm_fn(void);\n"
        )
        assert self.names(text) == {"rm_fn"}

    def test_extern_c_block_declarations_are_kept(self) -> None:
        """Declarations inside an extern "C" block are kept."""
        text = (
            '#ifdef __cplusplus\nextern "C" {\n#endif\n'
            "int rm_inside(void);\n"
            "#ifdef __cplusplus\n}\n#endif\n"
        )
        assert self.names(text) == {"rm_inside"}

    def test_backslash_continued_macro_is_not_declared(self) -> None:
        """A macro continued over lines with a backslash is not a declaration."""
        text = "#define rm_long(a) \\\n    ((a) + 1)\nint rm_after(void);\n"
        assert self.names(text) == {"rm_after"}

    def test_non_rm_names_are_ignored(self) -> None:
        """Names that do not start with rm_ are ignored, in any case."""
        text = "int other_fn(void);\nint xrm_fn(void);\nint RM_UPPER(void);\n"
        assert not self.names(text)


class ProcessLaunchTest(unittest.TestCase):
    """Direct process execution preserves capture and failure semantics."""

    def setUp(self) -> None:
        """Load the documentation generator without running its CLI."""
        path = Path(__file__).parent / "capi_docs/gen_settings_sections.py"
        spec = importlib.util.spec_from_file_location("settings_sections", path)
        assert spec is not None
        assert spec.loader is not None
        self.generator = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.generator)

    def test_capture_success_and_large_streams(self) -> None:
        """Capture stdout even when both output streams exceed pipe capacity."""
        command = [
            sys.executable,
            "-c",
            'import sys; sys.stderr.write("e" * 200000); print("o" * 200000)',
        ]
        assert self.generator.run_command(command, capture=True) == "o" * 200000 + "\n"

    def test_capture_failure_keeps_both_streams(self) -> None:
        """A failing example reports its exit code and captured streams."""
        command = [
            sys.executable,
            "-c",
            'import sys; print("out"); print("err", file=sys.stderr); sys.exit(7)',
        ]
        failure = None
        try:
            self.generator.run_command(command, capture=True)
        except subprocess.CalledProcessError as error:
            failure = (error.returncode, error.stdout, error.stderr)
        assert failure == (7, "out\n", "err\n")

    def test_uncaptured_success_and_failure(self) -> None:
        """The compiler path accepts success and rejects a nonzero exit."""
        assert self.generator.run_command([sys.executable, "-c", "pass"], capture=False) == ""
        failure = None
        try:
            self.generator.run_command([sys.executable, "-c", "raise SystemExit(3)"], capture=False)
        except subprocess.CalledProcessError as error:
            failure = error.returncode
        assert failure == 3

    def test_export_capture_and_literal_arguments(self) -> None:
        """The resolved nm receives filenames literally and its stdout is parsed."""
        with tempfile.TemporaryDirectory() as directory:
            executable = Path(directory) / "nm"
            executable.write_text(
                f"#!{sys.executable}\nimport sys\n"
                'assert sys.argv[1:] == ["-g", "--defined-only", "missing;file"]\n'
                'print("00000000 T rm_test")\n'
            )
            executable.chmod(0o700)
            with patch.object(check_c_exports.shutil, "which", return_value=str(executable)):
                assert check_c_exports.exported_names("missing;file") == {"rm_test"}


if __name__ == "__main__":
    unittest.main()
