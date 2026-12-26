import re
def func(s):
    return re.sub("abc", "", s)  # RUF055

# cdef function
cdef str cdef_re(str s):
    return re.sub("abc", "x", s)  # RUF055

# cpdef function
cpdef str cpdef_re(str s):
    return re.split("abc", s)  # RUF055

# cdef class
cdef class RegexClass:
    def process(self, str s):
        return re.sub("abc", "", s)  # RUF055
