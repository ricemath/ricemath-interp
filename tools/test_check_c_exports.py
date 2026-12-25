"""Unit tests for the header reader of tools/check_c_exports.py.

Run: python3 -I tools/test_check_c_exports.py
"""

import importlib.util
import os
import unittest

_HERE = os.path.dirname(os.path.abspath(__file__))
_SPEC = importlib.util.spec_from_file_location(
    "check_c_exports", os.path.join(_HERE, "check_c_exports.py")
)
assert _SPEC is not None
assert _SPEC.loader is not None
check_c_exports = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(check_c_exports)


class HeaderNamesTest(unittest.TestCase):
    def names(self, text):
        return check_c_exports.header_names(text)

    def test_name_inside_comment_is_ignored(self) -> None:
        text = "/* rm_old_thing(double) was removed */\nint32_t rm_new_thing(double x);\n"
        assert self.names(text) == {"rm_new_thing"}
        assert self.names("// rm_gone(void);\n") == set()

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        text = "int32_t rm_run(int32_t (*rm_callback)(double x), double *out);\n"
        assert self.names(text) == {"rm_run"}

    def test_declaration_spread_over_three_lines(self) -> None:
        text = (
            "int32_t rm_wide(const double *x,\n"
            "                size_t n,\n"
            "                double *out);\n"
        )
        assert self.names(text) == {"rm_wide"}

    def test_macro_and_typedef_are_ignored(self) -> None:
        text = (
            "#define rm_macro(x) ((x) + 1)\n"
            "typedef int32_t (*rm_fn_ptr)(double);\n"
            "typedef struct rm_thing { int32_t (*rm_field)(void); } rm_thing;\n"
            "int32_t rm_real(void);\n"
        )
        assert self.names(text) == {"rm_real"}

    def test_static_inline_function_is_ignored(self) -> None:
        text = "static inline int32_t rm_helper(int32_t x) { return x; }\nint32_t rm_api(void);\n"
        assert self.names(text) == {"rm_api"}

    def test_macro_continuation_line_is_ignored(self) -> None:
        text = "#define LONG(a) \\\n    rm_cont(a)\nint32_t rm_after(void);\n"
        assert self.names(text) == {"rm_after"}

    def test_non_prefixed_names_are_ignored(self) -> None:
        assert self.names("int32_t other_fn(void);\n") == set()


if __name__ == "__main__":
    unittest.main()
