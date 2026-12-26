import re

# W605: an invalid escape sequence in a string literal means the same thing in Cython as
# in Python, and the fix (raw-stringing or escaping the backslash) is valid Cython.
PATTERN = re.compile("\d+")  # W605

cdef str C_PATTERN = "\w+"  # W605


cpdef void test_cpdef_escapes():
    s = "test\path"  # W605
    return


cdef class Matcher:
    cdef str pattern

    def __init__(self):
        self.pattern = "a\.b"  # W605

    def search(self, text):
        # No diagnostic: a raw string has no invalid escapes.
        return re.search(r"\d+", text)
