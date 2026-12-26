# Python pattern that triggers PTH117
import os.path
from pathlib import Path

p = "/foo"
os.path.isabs(p)  # PTH117

# Cython context
cdef void test_isabs():
    cdef str p = "/foo"
    os.path.isabs(p)  # PTH117

cpdef object test_isabs_cpdef(str p):
    return os.path.isabs(p)  # PTH117

# Cython pattern in cdef class
cdef class AbsChecker:
    def check(self, str p):
        return os.path.isabs(p)  # PTH117

# Negative case: using pathlib instead
path = Path("/foo")
is_absolute = path.is_absolute()
