#!/usr/bin/env python3
"""Unit tests for the header reader of tools/check_c_exports.py.

Run: python3 -I tools/test_check_c_exports.py
"""

import importlib
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

check_c_exports = importlib.import_module("check_c_exports")


class HeaderNamesTest(unittest.TestCase):
    def names(self, text):
        return check_c_exports.header_names(text)

    def test_name_in_comment_is_not_a_declaration(self):
        text = "/* rm_only_in_comment(x) is not here */\n// rm_line_comment(void);\nint32_t rm_real(double x);\n"
        self.assertEqual(self.names(text), {"rm_real"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = "int32_t rm_apply(int32_t (*rm_callback)(double value), double x);\n"
        self.assertEqual(self.names(text), {"rm_apply"})

    def test_declaration_across_three_lines(self):
        text = "int32_t\nrm_wrapped_name(\n    const double *x,\n    size_t n);\n"
        self.assertEqual(self.names(text), {"rm_wrapped_name"})

    def test_macro_is_not_a_declaration(self):
        text = "#define rm_macro_value(a) ((a) + 1)\n#define RM_CONTINUED \\\n  rm_continued(1)\nint32_t rm_kept(void);\n"
        self.assertEqual(self.names(text), {"rm_kept"})

    def test_typedef_and_struct_fields_are_not_declarations(self):
        text = (
            "typedef int32_t (*rm_fn_type)(int32_t);\n"
            "typedef struct rm_holder {\n    int32_t (*rm_field)(double);\n} rm_holder;\n"
            "int32_t rm_after_struct(void);\n"
        )
        self.assertEqual(self.names(text), {"rm_after_struct"})

    def test_static_inline_function_is_not_a_declaration(self):
        text = "static inline int32_t rm_helper(int32_t v) {\n    return rm_other(v);\n}\nint32_t rm_public(void);\n"
        self.assertEqual(self.names(text), {"rm_public"})

    def test_extern_c_block_is_transparent(self):
        text = 'extern "C" {\nint32_t rm_in_c_block(void);\n}\n'
        self.assertEqual(self.names(text), {"rm_in_c_block"})

    def test_non_rm_names_are_ignored(self):
        text = "int32_t other_function(void);\nint32_t rm_only(void);\n"
        self.assertEqual(self.names(text), {"rm_only"})


if __name__ == "__main__":
    unittest.main()
