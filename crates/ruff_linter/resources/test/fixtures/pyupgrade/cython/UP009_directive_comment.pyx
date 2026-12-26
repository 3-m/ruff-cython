# cython: language_level=3, c_string_encoding=utf-8
# distutils: language=c++
# UP009 must not report either line above. Both are Cython directive comments, and the first
# one matches PEP 263's pattern only by accident: `c_string_encoding` ends in `coding`.
# Deleting it would drop `language_level=3` as well, silently moving the module to Cython's
# default language level of 2, where `print` is a statement and `/` is classic division.
#
# Cython makes the same distinction itself: `detect_opened_file_encoding` in `Cython/Utils.py`
# matches `c_string_encoding` and warns that it is a directive, not an encoding.

x = 1
