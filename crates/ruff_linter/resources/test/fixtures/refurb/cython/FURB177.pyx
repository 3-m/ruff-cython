# FURB177: implicit-cwd
# Use Path.cwd() explicitly instead of Path(".")

from pathlib import Path

# Python baseline - should fire
current = Path(".").resolve()  # FURB177

# cdef function
cdef void cdef_path():
    p1 = Path(".").resolve()  # FURB177
    p2 = Path(".").resolve()  # FURB177

# cpdef function
cpdef object cpdef_path():
    return Path(".").resolve()  # FURB177

# cdef class with methods
cdef class PathHelper:
    def def_method(self):
        return Path(".").resolve()  # FURB177
    
    cdef object cdef_method(self):
        return Path(".").resolve()  # FURB177
    
    cpdef object cpdef_method(self):
        return Path(".").resolve()  # FURB177

# Negative case - should not fire
correct = Path.cwd() / "file.txt"
ok = Path("foo")
