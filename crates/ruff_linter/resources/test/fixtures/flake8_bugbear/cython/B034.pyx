# B034: re.sub positional args
import re

# Python case: positional count argument
result = re.sub("pattern", "replacement", "text", 1)  # B034

# Cython cdef function context
cdef void test_b034():
    cdef str pattern = "pattern"
    cdef str repl = "replacement"
    cdef str text = "text"
    # Should fire: positional count arg
    re.sub(pattern, repl, text, 1)  # B034

# Cython cpdef function
cpdef void cpdef_test_b034():
    re.sub("pat", "repl", "text", 1)  # B034

# Cython cdef class
cdef class ReSubChecker:
    def check_sub(self):
        re.sub("pattern", "replacement", "text", 1)  # B034

    # Should not fire: keyword arg
    def ok_case(self):
        re.sub("pattern", "replacement", "text", count=1)
