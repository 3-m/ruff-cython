# FURB167: regex-flag-alias
# Use re.IGNORECASE instead of re.I

import re

# Python baseline - should fire
pattern = re.compile(r"test", re.I)  # FURB167
match = re.search(r"pattern", re.M | re.I)  # FURB167

# cdef function
cdef void cdef_regex():
    p1 = re.compile(r"test", re.S)  # FURB167
    p2 = re.compile(r"regex", re.M)  # FURB167

# cpdef function
cpdef object cpdef_regex(str pattern):
    return re.compile(pattern, re.I)  # FURB167

# cdef class with methods
cdef class RegexMatcher:
    def def_method(self):
        return re.compile(r"test", re.M)  # FURB167
    
    cdef object cdef_method(self):
        return re.search(r"pattern", re.S)  # FURB167
    
    cpdef object cpdef_method(self, str pat):
        return re.compile(pat, re.I)  # FURB167

# Negative case - should not fire
correct_pattern = re.compile(r"test", re.IGNORECASE)
ok = re.compile(r"pattern", re.MULTILINE)
