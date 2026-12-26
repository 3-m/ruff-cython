import os
from pathlib import Path

# Python def baseline - should report
def py_func():
    is_link = os.path.islink("/foo")  # PTH114
    return is_link

# cdef function - should report
cdef void cdef_func():
    os.path.islink("/foo")  # PTH114

# cpdef function - should report
cpdef object cpdef_func():
    return os.path.islink("/bar")  # PTH114

# cdef class with methods - should report
cdef class MyPath:
    cdef void check_link(self):
        os.path.islink("/baz")  # PTH114
    
    def py_method(self):
        os.path.islink("/qux")  # PTH114
    
    cpdef bint is_link_cpdef(self):
        return os.path.islink("/link")  # PTH114

# Negative case - should not report (no call to os.path.islink)
def negative_case():
    path = Path("/foo")
    return path.is_symlink()
